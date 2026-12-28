/* The little of FFmpeg the player needs: a file held in memory goes in,
 * RGBA pictures and 48 kHz stereo 16-bit sound come out, in file order. */
#include <stdint.h>
#include <string.h>
#include <libavcodec/avcodec.h>
#include <libavformat/avformat.h>
#include <libswresample/swresample.h>
#include <libswscale/swscale.h>

#define RATE 48000

typedef struct {
    const uint8_t *data;
    int64_t size, at;
    AVIOContext *io;
    AVFormatContext *format;
    AVCodecContext *video, *audio;
    int video_index, audio_index;
    struct SwsContext *scale;
    SwrContext *resample;
    AVPacket *packet;
    AVFrame *frame;
    uint8_t *out;
    unsigned out_size;
    int pending; /* the decoder that may still hold frames, or -1 */
    int draining;
    double video_end, audio_end;
    int raw; /* keep the file's own times: fragments of a stream */
} Media;

static int read_bytes(void *opaque, uint8_t *buf, int len) {
    Media *m = opaque;
    int64_t left = m->size - m->at;
    if (left <= 0) return AVERROR_EOF;
    if (len > left) len = (int)left;
    memcpy(buf, m->data + m->at, len);
    m->at += len;
    return len;
}

static int64_t seek_bytes(void *opaque, int64_t offset, int whence) {
    Media *m = opaque;
    if (whence & AVSEEK_SIZE) return m->size;
    if ((whence & ~AVSEEK_FORCE) == SEEK_CUR) offset += m->at;
    if ((whence & ~AVSEEK_FORCE) == SEEK_END) offset += m->size;
    if (offset < 0 || offset > m->size) return -1;
    return m->at = offset;
}

void media_close(Media *m) {
    if (!m) return;
    avcodec_free_context(&m->video);
    avcodec_free_context(&m->audio);
    avformat_close_input(&m->format);
    if (m->io) av_freep(&m->io->buffer);
    avio_context_free(&m->io);
    sws_freeContext(m->scale);
    swr_free(&m->resample);
    av_packet_free(&m->packet);
    av_frame_free(&m->frame);
    av_free(m->out);
    av_free(m);
}

static AVCodecContext *open_stream(Media *m, enum AVMediaType type, int *index) {
    const AVCodec *codec = NULL;
    *index = av_find_best_stream(m->format, type, -1, -1, &codec, 0);
    if (*index < 0 || !codec) return NULL;
    AVCodecContext *context = avcodec_alloc_context3(codec);
    if (!context) return NULL;
    if (avcodec_parameters_to_context(context, m->format->streams[*index]->codecpar) < 0) goto fail;
    context->thread_count = 0; /* one per processor */
    if (avcodec_open2(context, codec, NULL) < 0) goto fail;
    return context;
fail:
    avcodec_free_context(&context);
    return NULL;
}

static void detach(Media *m) {
    avformat_close_input(&m->format);
    if (m->io) av_freep(&m->io->buffer);
    avio_context_free(&m->io);
    av_packet_unref(m->packet);
    m->pending = -1;
    m->draining = 0;
}

/* Reads `data`, which must outlive its use. Decoders already open are kept, so
 * the next fragment of a stream carries on from the last. */
static int attach(Media *m, const uint8_t *data, size_t size) {
    m->data = data;
    m->size = (int64_t)size;
    m->at = 0;
    uint8_t *buffer = av_malloc(32768);
    if (!buffer) return -1;
    m->io = avio_alloc_context(buffer, 32768, 0, m, read_bytes, NULL, seek_bytes);
    if (!m->io) { av_free(buffer); return -1; }
    m->format = avformat_alloc_context();
    if (!m->format) return -1;
    m->format->pb = m->io;
    if (avformat_open_input(&m->format, NULL, NULL, NULL) < 0) return -1;
    if (avformat_find_stream_info(m->format, NULL) < 0) return -1;
    if (!m->video) m->video = open_stream(m, AVMEDIA_TYPE_VIDEO, &m->video_index);
    else m->video_index = av_find_best_stream(m->format, AVMEDIA_TYPE_VIDEO, -1, -1, NULL, 0);
    if (!m->audio) m->audio = open_stream(m, AVMEDIA_TYPE_AUDIO, &m->audio_index);
    else m->audio_index = av_find_best_stream(m->format, AVMEDIA_TYPE_AUDIO, -1, -1, NULL, 0);
    return m->video || m->audio ? 0 : -1;
}

/* NULL when there is nothing playable. */
Media *media_open(const uint8_t *data, size_t size, int raw) {
    av_log_set_level(AV_LOG_QUIET);
    Media *m = av_mallocz(sizeof(Media));
    if (!m) return NULL;
    m->raw = raw;
    m->pending = -1;
    m->packet = av_packet_alloc();
    m->frame = av_frame_alloc();
    if (!m->packet || !m->frame || attach(m, data, size) < 0) goto fail;
    return m;
fail:
    media_close(m);
    return NULL;
}

int media_reload(Media *m, const uint8_t *data, size_t size) {
    detach(m);
    return attach(m, data, size);
}

void media_info(const Media *m, int *width, int *height, double *duration) {
    *width = m->video ? m->video->width : 0;
    *height = m->video ? m->video->height : 0;
    *duration = m->format && m->format->duration > 0 ? (double)m->format->duration / AV_TIME_BASE : 0.0;
}

static double seconds(Media *m, int index, int64_t pts, double otherwise) {
    AVStream *s = m->format->streams[index];
    if (pts == AV_NOPTS_VALUE) return otherwise;
    int64_t start = m->raw || s->start_time == AV_NOPTS_VALUE ? 0 : s->start_time;
    return (pts - start) * av_q2d(s->time_base);
}

static int picture(Media *m, uint8_t **out, int *len, int *w, int *h, double *pts) {
    AVFrame *f = m->frame;
    int size = f->width * f->height * 4;
    av_fast_malloc(&m->out, &m->out_size, size + 64);
    if (!m->out) return -1;
    m->scale = sws_getCachedContext(m->scale, f->width, f->height, f->format, f->width, f->height,
                                    AV_PIX_FMT_RGBA, SWS_FAST_BILINEAR, NULL, NULL, NULL);
    if (!m->scale) return -1;
    uint8_t *planes[4] = { m->out };
    int strides[4] = { f->width * 4 };
    sws_scale(m->scale, (const uint8_t *const *)f->data, f->linesize, 0, f->height, planes, strides);
    *pts = seconds(m, m->video_index, f->best_effort_timestamp, m->video_end);
    m->video_end = *pts;
    *out = m->out; *len = size; *w = f->width; *h = f->height;
    return 1;
}

static int sound(Media *m, uint8_t **out, int *len, double *pts) {
    AVFrame *f = m->frame;
    if (!m->resample) {
        AVChannelLayout stereo = AV_CHANNEL_LAYOUT_STEREO;
        if (swr_alloc_set_opts2(&m->resample, &stereo, AV_SAMPLE_FMT_S16, RATE,
                                &f->ch_layout, f->format, f->sample_rate, 0, NULL) < 0
            || swr_init(m->resample) < 0) return -1;
    }
    int room = swr_get_out_samples(m->resample, f->nb_samples);
    if (room < 0) return -1;
    av_fast_malloc(&m->out, &m->out_size, room * 4 + 64);
    if (!m->out) return -1;
    int got = swr_convert(m->resample, &m->out, room, (const uint8_t **)f->extended_data, f->nb_samples);
    if (got < 0) return -1;
    *pts = seconds(m, m->audio_index, f->best_effort_timestamp, m->audio_end);
    m->audio_end = *pts + (double)got / RATE;
    *out = m->out; *len = got * 4;
    return 2;
}

/* 1: a picture, 2: sound, 0: the end, -1: broken. `out` is valid until the next call. */
int media_next(Media *m, uint8_t **out, int *len, int *w, int *h, double *pts) {
    for (;;) {
        if (m->pending >= 0) {
            AVCodecContext *c = m->pending == m->video_index ? m->video : m->audio;
            int got = avcodec_receive_frame(c, m->frame);
            if (got == 0) {
                int made = c == m->video ? picture(m, out, len, w, h, pts) : sound(m, out, len, pts);
                av_frame_unref(m->frame);
                return made;
            }
            m->pending = -1;
        }
        if (!m->format) return 0;
        if (m->draining) {
            /* Ask each decoder once for what it still holds. */
            if (m->draining == 1) {
                m->draining = 2;
                if (m->video) { avcodec_send_packet(m->video, NULL); m->pending = m->video_index; continue; }
            }
            if (m->draining == 2) {
                m->draining = 3;
                if (m->audio) { avcodec_send_packet(m->audio, NULL); m->pending = m->audio_index; continue; }
            }
            return 0;
        }
        if (av_read_frame(m->format, m->packet) < 0) {
            /* A fragment of a stream ends without ending the decoders, which
             * would then refuse the next one. */
            if (m->raw) return 0;
            m->draining = 1;
            continue;
        }
        AVCodecContext *c = NULL;
        if (m->video && m->packet->stream_index == m->video_index) c = m->video;
        if (m->audio && m->packet->stream_index == m->audio_index) c = m->audio;
        if (c && avcodec_send_packet(c, m->packet) == 0) m->pending = m->packet->stream_index;
        av_packet_unref(m->packet);
    }
}

/* Goes to the key picture at or before `to`. */
int media_seek(Media *m, double to) {
    if (av_seek_frame(m->format, -1, (int64_t)(to * AV_TIME_BASE), AVSEEK_FLAG_BACKWARD) < 0) return -1;
    if (m->video) avcodec_flush_buffers(m->video);
    if (m->audio) avcodec_flush_buffers(m->audio);
    swr_free(&m->resample);
    m->pending = -1;
    m->draining = 0;
    m->video_end = m->audio_end = to;
    return 0;
}

#!/bin/sh
# Builds the small static FFmpeg the browser links: MP4 with H.264 and AAC.
# usage: build-ffmpeg.sh <prefix> [cross prefix, e.g. aarch64-linux-gnu- and arch]
# LGPL v2.1: no --enable-gpl and no --enable-nonfree here.
set -e
prefix=$(mkdir -p "$1" && cd "$1" && pwd)
cross=""
[ -n "$2" ] && cross="--enable-cross-compile --cross-prefix=$2 --arch=$3 --target-os=linux"
case "$2" in *mingw32-) cross="--enable-cross-compile --cross-prefix=$2 --arch=$3 --target-os=mingw32" ;; esac
# The NDK: its compiler carries the API level in its name.
case "$2" in *linux-android) bin=${2%/*}; cross="--enable-cross-compile --arch=$3 --target-os=android --cc=${2}29-clang --ar=$bin/llvm-ar --nm=$bin/llvm-nm --ranlib=$bin/llvm-ranlib --strip=$bin/llvm-strip" ;; esac
[ -n "$FFMPEG_SRC" ] || { FFMPEG_SRC=$(mktemp -d)/ffmpeg; git clone -q --depth 1 -b n7.1.2 https://github.com/FFmpeg/FFmpeg "$FFMPEG_SRC"; }
work=$(mktemp -d)
cd "$work"
"$FFMPEG_SRC/configure" --prefix="$prefix" $cross \
  --enable-static --disable-shared --enable-pic --disable-autodetect \
  --disable-programs --disable-doc --disable-debug --disable-network \
  --disable-everything --disable-avdevice --disable-avfilter --disable-postproc \
  --enable-demuxer=mov --enable-decoder=h264,aac --enable-parser=h264,aac \
  --enable-swscale --enable-swresample >/dev/null
make -j"$(nproc)" >/dev/null
make install >/dev/null
rm -rf "$work"

//! Plays a file's sound and counts its pictures: `play file.mp4`.

fn main() {
    let path = std::env::args().nth(1).expect("a file");
    let player = kyanite_media::Player::new(std::fs::read(path).expect("read"), || {}).expect("playable");
    player.send(kyanite_media::Command::Play);
    let (started, mut pictures) = (std::time::Instant::now(), 0);
    while !player.status().ended {
        pictures += usize::from(player.take_picture().is_some());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    std::thread::sleep(std::time::Duration::from_millis(500));
    println!("{pictures} pictures in {:.2?}: {:?}", started.elapsed(), player.status());
}

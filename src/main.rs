use std::time::{Duration, Instant};
use std::thread;
mod download;
use download::download_file;


fn main() {
    let URL = "https://royalcast.com.br/files".to_string();
    let filename_list = vec![
        "arquivo_1.jpg",
        "arquivo_2.jpg",
        "arquivo_3.jpg",
        "arquivo_4.jpg",
        "arquivo_5.jpg",
        "arquivo_6.jpg",
        "arquivo_7.jpg",
        "arquivo_8.jpg",
        "arquivo_9.jpg",
    ];

    let start = Instant::now();

    let mut handles = vec![];
    for filename in filename_list {
        let url_cloned = URL.clone();
        let h = thread::spawn(move ||{
            download_file(url_cloned.as_str(), filename);
        });
        handles.push(h);
    }
    for h in handles{
        h.join().unwrap();
    }
    let duration: Duration = start.elapsed();
    println!(
        "Downloaded files in {:.1} seconds",
        duration.as_millis() as f32 / 1000.
    );
}


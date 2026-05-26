mod searcher;
use searcher::search_in_chunk;
use std::thread;

fn main() {
    let logs = vec![
        "INFO 192.168.0.1 - Get /index.html",
        "ERROR 192.168.0.5 - Connection timeout",
        "WARN 192.168.0.2 - Disk full warning",
        "INFO 192.168.0.3 - Post /login",
        "ERROR 192.168.0.9 - Authentication failed",
        "INFO 192.168.0.1 - Get /index.html",
        "ERROR 192.168.0.5 - Connection timeout",
        "WARN 192.168.0.2 - Disk full warning",
        "INFO 192.168.0.3 - Post /login",
        "ERROR 192.168.0.9 - Authentication failed",
        "INFO 192.168.0.1 - Get /index.html",
        "ERROR 192.168.0.5 - Connection timeout",
        "WARN 192.168.0.2 - Disk full warning",
        "INFO 192.168.0.3 - Post /login",
        "ERROR 192.168.0.9 - Authentication failed",
        "INFO 192.168.0.1 - Get /index.html",
        "ERROR 192.168.0.5 - Connection timeout",
        "WARN 192.168.0.2 - Disk full warning",
        "INFO 192.168.0.3 - Post /login",
        "ERROR 192.168.0.9 - Authentication failed",
        "INFO 192.168.0.1 - Get /index.html",
        "ERROR 192.168.0.5 - Connection timeout",
        "WARN 192.168.0.2 - Disk full warning",
        "ERROR 192.168.0.9 - Authentication failed",
    ];
    
    let mut final_result = Vec::new();
    let chunks = logs.chunks(logs.len() / 2);

    thread::scope(|s| {
        let mut handlers = Vec::new();
        for chunk in chunks {
            let handle = s.spawn(|| {
                search_in_chunk(chunk, "ERROR")
            });
            handlers.push(handle);
        }
        for handler in handlers {
            let result = handler.join().unwrap();
            final_result.extend(result);
        }
    });
    println!("{:?}", final_result);
}

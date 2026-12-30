use vernier_core::config::data_dir;
use vernier_core::providers::service::MarketService;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn main() {
    let days = std::env::args()
        .find_map(|a| a.strip_prefix("--days=").and_then(|v| v.parse::<u32>().ok()))
        .unwrap_or(365)
        .clamp(30, 3650);
    let force = std::env::args().any(|a| a == "--force");
    let svc = Arc::new(MarketService::new(None, &data_dir()));
    let bg = svc.clone();
    let start = Instant::now();
    let handle = std::thread::spawn(move || bg.sync_history(days, force));
    loop {
        let st = svc.history_sync_status(days);
        eprintln!(
            "[{:>4}s] running={} {}/{} ok={} failed={} {}",
            start.elapsed().as_secs(),
            st.running,
            st.done,
            st.total,
            st.ok,
            st.failed,
            st.message
        );
        std::thread::sleep(Duration::from_secs(5));
        if !st.running && start.elapsed().as_secs() > 1 {
            match handle.join() {
                Ok(Ok(st)) => {
                    println!(
                        "DONE days={} stocks={} daily_bars={} failed={} updated={} range={}~{} size_mb={:.1} db={}",
                        days,
                        st.stock_count,
                        st.daily_bars,
                        st.failed,
                        st.updated_at,
                        st.earliest,
                        st.latest,
                        st.size_bytes as f64 / 1_048_576.0,
                        st.db_path
                    );
                    return;
                }
                Ok(Err(e)) => {
                    eprintln!("FAILED: {e}");
                    std::process::exit(1);
                }
                Err(_) => std::process::exit(2),
            }
        }
    }
}

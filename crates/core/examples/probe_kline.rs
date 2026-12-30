use vernier_core::config::data_dir;
use vernier_core::domain::Period;
use vernier_core::providers::service::MarketService;
use std::time::Instant;
fn main() {
    let svc = MarketService::new(None, &data_dir());
    for (sym, p) in [("600519", Period::Daily), ("000001", Period::Daily), ("600519", Period::Weekly), ("600519", Period::Monthly)] {
        let t = Instant::now();
        match svc.kline(sym, p, 640) {
            Ok(b) => println!("{sym} {:?}: {} bars, {}..{} in {:?}", p, b.len(), b.first().map(|x| x.date.as_str()).unwrap_or(""), b.last().map(|x| x.date.as_str()).unwrap_or(""), t.elapsed()),
            Err(e) => println!("{sym} {:?} ERR {e}", p),
        }
    }
    let t = Instant::now();
    match svc.quote("600519") { Ok(q) => println!("quote {} {} {} {}", q.name, q.price, q.source, q.updated_at), Err(e) => println!("quote ERR {e}") }
    println!("quote took {:?}", t.elapsed());
}

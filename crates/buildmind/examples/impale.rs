//! Công cụ dev: đọc kết quả `runeglass-pobengine --example impale`, in vòng Impale và giá trị từng lựa chọn.
//! cargo run -p runeglass-buildmind --example impale -- <impale.json> [phần projectile trúng, mặc định 0.5]
use runeglass_buildmind::impale::{Assume, Raw};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let r: Raw = serde_json::from_str(&std::fs::read_to_string(&a[1]).unwrap()).unwrap();
    let mut how = Assume::default();
    if let Some(x) = a.get(2) {
        how.land = x.parse().unwrap();
    }
    let (s, e, c) = r.best(how).expect("build không có vòng Impale");
    println!(
        "{} (bộ {}) -> {} (bộ {})\n{c:?}\nmỗi giây {:.0}",
        s.name,
        s.set,
        e.name,
        e.set,
        c.per_second()
    );
    for (name, drop, gain) in r.values(s, e, how) {
        match gain {
            Some(g) => println!("{:+6.1}%  {name}  {drop:?}", (g.exp() - 1.0) * 100.0),
            None => println!("cần có   {name}  {drop:?}"),
        }
    }
}

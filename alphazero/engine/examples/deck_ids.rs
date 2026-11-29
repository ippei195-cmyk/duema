use dmengine::cards::*;
fn main() {
    let name = std::env::args().nth(1).unwrap();
    let d = deck(&name);
    let mut m: Vec<(&str, usize)> = vec![];
    for c in d { let id = def(c).id; if let Some(e) = m.iter_mut().find(|e| e.0 == id) { e.1 += 1 } else { m.push((id, 1)) } }
    println!("[{}]", m.iter().map(|(i, n)| format!("[{:?},{}]", i, n)).collect::<Vec<_>>().join(","));
}

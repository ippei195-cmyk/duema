use dmengine::cards::*;
fn main() {
    let all = all();
    let v: Vec<String> = all.iter().map(|&c| format!("[{:?}, {:?}]", def(c).id, def(c).main.name)).collect();
    println!("[{}]", v.join(", "));
    // 外したデッキ（4,9,12,13）にだけ入っているカードの番号
    let skip = [4usize, 9, 12, 13];
    let mut ex = vec![];
    for (i, &c) in all.iter().enumerate() {
        let inn = |d: usize| deck(DECKS[d]).contains(&c);
        if skip.iter().any(|&d| inn(d)) && !(0..DECKS.len()).filter(|d| !skip.contains(d)).any(inn) { ex.push(i); }
    }
    eprintln!("{:?}", ex);
}

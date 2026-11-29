// 対局の途中の盤面を対戦卓と同じ形の数字の並びにして出す（wasm のテスト用）。
use dmengine::cards::*;
use dmengine::engine::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (d0, d1, seed, steps): (&str, &str, u64, usize) = (&a[1], &a[2], a[3].parse().unwrap(), a[4].parse().unwrap());
    let mut g = Game::new(&deck(d0), &deck(d1), seed);
    let mut r = dmengine::rng::Rng::new(seed);
    let mut k = 0;
    while g.winner.is_none() && (k < steps || g.decision.as_ref().unwrap().kind != DK::Main) {
        let n = g.decision.as_ref().unwrap().opts.len();
        g.step(r.below(n));
        k += 1;
    }
    let all = all();
    let ix = |c: C| all.iter().position(|&x| x == c).unwrap() as i32;
    let tp = g.tp;
    let mut out = vec![1, g.turn as i32, g.ps[tp].charged as i32, 50, 12345];
    for p in [tp, 1 - tp] {
        let q = &g.ps[p];
        out.push(q.hand.len() as i32); for c in &q.hand { out.extend([ix(c.c), c.uid as i32, 0, 0]); }
        out.push(q.mana.len() as i32); for m in &q.mana { out.extend([ix(m.card.c), m.card.uid as i32, m.tapped as i32, 0]); }
        let nb = q.battle.len() + q.tama.len();
        out.push(nb as i32);
        for c in &q.battle { out.extend([ix(c.card.c), c.card.uid as i32, c.tapped as i32 | (c.sick as i32) << 1]); out.push(c.under.len() as i32); for u in &c.under { out.extend([ix(u.c), u.uid as i32]); } }
        for c in &q.tama { out.extend([ix(c.c), c.uid as i32, 0, 0]); }
        out.push(q.shields.len() as i32); for s in &q.shields { out.extend([ix(s.card.c), s.card.uid as i32, (s.faceup as i32) << 2, 0]); }
        out.push(q.grave.len() as i32); for c in &q.grave { out.extend([ix(c.c), c.uid as i32, 0, 0]); }
        out.push(q.deck.len() as i32); for c in &q.deck { out.extend([ix(c.c), c.uid as i32, 0, 0]); }
    }
    let net = a.get(5).map(|p| dmengine::net::Net::load(p).unwrap());
    let res = dmengine::bridge::decide(&out, net.as_ref());
    eprintln!("native {:?} tama {} {}", res, g.ps[tp].tama.len(), g.ps[1-tp].tama.len());
    println!("{}", out.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
}

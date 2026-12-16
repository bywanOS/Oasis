// Probe live Kugou (BUKAN unit test — jangan jalan di CI).
// Jalankan manual: cargo test --test live_kugou_probe -- --ignored --nocapture
use oasis::lyrics::kugou_lyrics;

#[test]
#[ignore]
fn kugou_live_qing_tian() {
    let got = kugou_lyrics("晴天", "周杰伦", 269.0);
    let l = got.expect("Kugou mengembalikan lirik untuk 晴天");
    assert!(l.synced, "lirik Kugou harus sinkron");
    assert!(l.lines.len() > 10, "baris lirik > 10, dapat {}", l.lines.len());
    assert!(
        l.lines.iter().any(|x| x.text.contains("故事的小黄花")),
        "baris '故事的小黄花' harus ada"
    );
    println!("Kugou live OK: {} baris sinkron", l.lines.len());
}

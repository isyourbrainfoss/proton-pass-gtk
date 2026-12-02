// SPDX-License-Identifier: GPL-3.0-or-later
//! Manual benchmark against `tests/bench/fake-pass-cli-bench.py` (fake data,
//! simulated pass-cli latency). Run with:
//! `PPG_BENCH_ITEMS=2000 PPG_BENCH_LATENCY_MS=300 xvfb-run -a cargo test --release --bin proton-pass-gtk bench_ -- --ignored --nocapture`
//! (add `PPG_BENCH_DEEP=1` to measure with “Search item contents” on).
use super::*;
use std::time::Instant;

async fn wait(ms: u64) {
    glib::timeout_future(Duration::from_millis(ms)).await;
}
async fn until(limit_ms: u64, mut f: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    while !f() {
        if t.elapsed().as_millis() as u64 > limit_ms {
            return false;
        }
        glib::timeout_future(Duration::from_millis(2)).await;
    }
    true
}
/// Wait for the next painted frame so layout/render cost is included.
async fn painted(w: &adw::ApplicationWindow) {
    let Some(clock) = w.frame_clock() else { return };
    let done = Rc::new(Cell::new(false));
    let d = done.clone();
    let id = clock.connect_after_paint(move |_| d.set(true));
    w.queue_draw();
    until(5_000, || done.get()).await;
    clock.disconnect(id);
}
fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

#[test]
#[ignore = "manual benchmark; needs a display and tests/bench/fake-pass-cli-bench.py"]
fn bench_large_vault() {
    // Opt-in only, so `--ignored` runs in CI skip it (it changes process env).
    let Some(n) = std::env::var("PPG_BENCH_ITEMS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    else {
        eprintln!("bench_large_vault skipped: set PPG_BENCH_ITEMS");
        return;
    };
    let cli = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/bench/fake-pass-cli-bench.py"
    );
    let config = std::env::temp_dir().join(format!("ppg-bench-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&config);
    let deep = std::env::var_os("PPG_BENCH_DEEP").is_some();
    if deep {
        std::fs::write(config.join("settings.ini"), "deep-search=true\n").ok();
    }
    // SAFETY: set before GTK starts any threads; the test runs single-threaded.
    unsafe {
        std::env::set_var("PPG_CONFIG_DIR", &config);
        std::env::set_var("PPG_PASS_CLI", cli);
        std::env::remove_var("PPG_BACKEND");
    }
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.isyourbrainfoss.ProtonPassGtk.Bench")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let t0 = Instant::now();
    let s = Window::new(&app);
    s.win.set_default_size(1280, 800);
    s.win.present();
    glib::MainContext::default().block_on(async {
        painted(&s.win).await;
        let first_paint = ms(t0);
        assert!(until(30_000, || s.vault_list.row_at_index(0).is_some()).await);
        painted(&s.win).await;
        let vaults = ms(t0);
        assert!(until(60_000, || s.items.borrow().len() == n && s.item_selection.n_items() as usize == n).await);
        painted(&s.win).await;
        let items = ms(t0);
        // Typing "account 0012" one key at a time (worst case: no debounce).
        let query = "account 0012";
        let mut per_key = vec![];
        for k in 1..=query.len() {
            let t = Instant::now();
            s.search.set_text(&query[..k]);
            s.filter();
            painted(&s.win).await;
            per_key.push(ms(t));
        }
        let max_key = per_key.iter().cloned().fold(0.0, f64::max);
        let avg_key = per_key.iter().sum::<f64>() / per_key.len() as f64;
        s.search.set_text("");
        s.filter();
        painted(&s.win).await;
        // Open an item, then a different one (deep search may be loading).
        let mut opens = vec![];
        for idx in [5usize, 1234 % n, 5] {
            let i = s.items.borrow()[idx].clone();
            let t = Instant::now();
            s.open(i.clone());
            assert!(until(60_000, || s.current.borrow().as_ref().is_some_and(|d| d.item.id == i.id)).await);
            painted(&s.win).await;
            opens.push(ms(t));
            wait(50).await;
        }
        eprintln!(
            "BENCH items={n} deep={deep} first_paint={first_paint:.0}ms vaults_shown={vaults:.0}ms items_shown={items:.0}ms \
             search_avg_key={avg_key:.1}ms search_max_key={max_key:.1}ms open={:.0}/{:.0}/{:.0}ms (first/second/reopen)",
            opens[0], opens[1], opens[2]
        );
    });
}

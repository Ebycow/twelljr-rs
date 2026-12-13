//! 別窓の中身。画面ごとに Serialize できる形にして、ラベルの同じ画面 (ui/src/screens) へ送る。
//!
//! 送る形は { look, body }。look はどの窓にも共通の見た目 (スキン・フォント・拡大率)、body は画面ごと。
//! 状態が変わるたびに main.rs の sync が作り直し、前に送ったものと違うときだけ送る。
//!
//! 別の画面での操作は [`act`] が受ける (デスクトップ版・Web 版の screen_act コマンド)。

use crate::win::Win;
use crate::state::{Core, Effect, romaji_color};
use serde::Serialize;
use serde_json::{Value, json};
use twelljr_core::detail::{Data, Kind};
use twelljr_core::ranking::{LapView, Table};
use twelljr_core::stats::{self, Font};
use twelljr_core::settings::Skin;
use twelljr_core::words::Mode;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Look<'a> {
    skin: Skin,
    palette: &'a str,
    page_bg: &'a str,
    font_set: u8,
    zoom: f32,
}

/// 窓の中身。作れないときは None (仮の画面が窓のタイトルだけを出す)
pub fn screen(c: &mut Core, w: Win) -> Option<Value> {
    let body = match w {
        Win::Detail => serde_json::to_value(detail(c)).ok()?,
        Win::Top15 => serde_json::to_value(top15(c)).ok()?,
        Win::Sougou => serde_json::to_value(sougou(c)).ok()?,
        Win::Daily => serde_json::to_value(rireki(c)).ok()?,
        Win::History => serde_json::to_value(all_rireki(c)).ok()?,
        Win::Sessions => serde_json::to_value(kidou(c)).ok()?,
        Win::KeyGuide => serde_json::to_value(key_guide(c)).ok()?,
        Win::Miss => json!({ "title": w.title(), "limit": c.settings.miss_limit.to_string(), "backspace": c.settings.backspace_mode }),
        Win::Indicator => json!({
            "title": w.title(),
            "ahead": format!("{:.1}", c.settings.indicator_ahead_step),
            "behind": format!("{:.1}", c.settings.indicator_behind_step),
        }),
        Win::Keika => json!({
            "title": w.title(),
            "show": [!c.settings.hide_elapsed, !c.settings.hide_laps, !c.settings.hide_misses],
        }),
        // Form_Load: Text1 = CStr(g_6300A0)
        Win::NigateSettei => json!({ "title": w.title(), "text": format!("{}", c.settings.weak_threshold) }),
        // 移植版だけの画面: 版と、非公式の移植であること、データの保存先
        Win::About => json!({ "title": w.title(), "version": env!("TWELLJR_VERSION"), "commit": env!("TWELLJR_COMMIT"), "dir": data_place(c) }),
        // 移植版だけの設定: ミスで中断した記録を残すか、データの保存先 (デスクトップ版はフォルダを開ける)、
        // 記録の引き継ぎ・バックアップ (web: ブラウザにダウンロードさせる)
        Win::Settings => json!({
            "title": w.title(),
            "saveMissAborts": c.settings.save_miss_aborts,
            "dir": data_place(c),
            "canOpen": !cfg!(target_arch = "wasm32"),
            "web": cfg!(target_arch = "wasm32"),
        }),
        // 移植版だけ: スキンの設定。今の形・配色・背景は look にある。ページの背景は Web 版だけ
        Win::Skin => json!({
            "title": w.title(),
            "web": cfg!(target_arch = "wasm32"),
            "skins": Skin::ALL.iter().map(|&k| json!([k.id(), crate::menu::skin_label(k)])).collect::<Vec<_>>(),
        }),
        // 移植版だけ: 音の設定 (ミスの音・タイプ音・ラップの音の種類・高さ・大きさ)
        Win::Sound => sound_view(&c.settings, w),
        // 移植版だけ: Web 版のメイン画面の幅 (px) を数値で固定する
        Win::WebSize => json!({ "title": w.title(), "text": c.settings.web_width.to_string() }),
        // 参考指標一覧 (frmReference)。開いたあとに開けない状態になったら中身なし
        Win::Reference => match twelljr_core::reference::Reference::new(&c.store, c.mode) {
            None => Value::Null,
            Some(r) => json!({
                "title": format!("Reference 〔 {} 〕", c.mode.label()),
                "first10": stats::vb_fixed(r.first10, 3),
                "rows": r.rows,
                "place": r.place,
            }),
        },
        Win::Heavy => match &c.heavy {
            None => Value::Null,
            // 一覧 (lists。9999 件まで) は送らない
            Some(h) => json!({
                "title": h.title,
                "left": h.left,
                "got": h.got.as_ref().map(|g| json!({
                    "pa": g.pa, "ja": g.ja, "pb": g.pb, "jb": g.jb,
                    "paC": g.pa_c, "jaC": g.ja_c, "pbC": g.pb_c, "jbC": g.jb_c,
                    "right": g.right, "rekidai": g.rekidai, "caption": g.caption, "total": g.total,
                })),
            }),
        },
        Win::Kana => kana(c),
        // 漢字は「漢　字」
        Win::Nigate => match &c.nigate {
            None => Value::Null,
            Some(n) => {
                let name = if n.mode == Mode::Kanji { "漢\u{3000}字" } else { n.mode.name() };
                n.view(format!("タイプウェル国語Ｒ 〔 {name} 〕 苦手語句練習"), romaji_color(n.mode))
            }
        },
        Win::Romaji => json!({ "title": w.title(), "romaji": c.settings.romaji, "upper": c.settings.uppercase }),
    };
    let s = &c.settings;
    let look = Look { skin: s.skin, palette: &s.palette, page_bg: &s.page_bg, font_set: s.font_set, zoom: s.zoom.clamp(0.9, 3.0) };
    Some(json!({ "look": look, "body": body }))
}

/// カナ別成績 (frmRomeBetu)。集計は開いたとき (とモードが変わったとき) だけ。
/// 枠は [通常タイム, ミスロス, サンプル数]。ページと通常 / ミスの切り替えは画面側
fn kana(c: &mut Core) -> Value {
    use twelljr_core::kana::{KANA_N, Marks, Stats, kana_label};
    let m = c.mode;
    if c.kana_stats.as_ref().is_none_or(|x| x.0 != m) {
        c.kana_stats = Some((m, Stats::from_store(&c.store, m)));
    }
    let Some((_, s)) = &c.kana_stats else { return Value::Null };
    let mk = Marks::new(s);
    let cells = |v: &[twelljr_core::kana::Cell]| v.iter().map(|x| json!([x.normal, x.loss, x.n])).collect::<Vec<_>>();
    // 漢字は「漢　字」、ことわざは原版どおり「カナ字別成績」
    let title = match m {
        Mode::Kihon => "カナ別成績 〔 基本常用語 〕",
        Mode::Katakana => "カナ別成績 〔 カタカナ語 〕",
        Mode::Kanji => "カナ別成績 〔 漢\u{3000}字 〕",
        Mode::Kotowaza => "カナ字別成績 〔 慣用句・ことわざ 〕",
    };
    json!({
        "title": title,
        "color": romaji_color(m),
        "labels": (0..KANA_N).map(|i| kana_label(i, m)).collect::<Vec<_>>(),
        "kana": cells(&s.kana),
        "vowel": cells(&s.vowel),
        "row": cells(&s.row),
        "marks": {
            "vowelFast": mk.vowel_fast, "vowelSlow": mk.vowel_slow,
            "rowFast": mk.row_fast, "rowSlow": mk.row_slow,
            "kanaFast": mk.kana_fast, "kanaSlow": mk.kana_slow,
        },
    })
}

/// データの保存先。Web 版はブラウザの IndexedDB
fn data_place(c: &Core) -> String {
    if cfg!(target_arch = "wasm32") {
        "このブラウザの中 (IndexedDB)".to_string()
    } else {
        c.store.dir().display().to_string()
    }
}

/// 別の画面での操作。what は操作の名前、arg はその引数 (なければ null)。
/// 状態を変えたあとにしてほしいことと、画面へ返す値 (なければ null) を返す
pub fn act(c: &mut Core, w: Win, what: &str, arg: &Value) -> (Effect, Value) {
    match (w, what) {
        // 記録詳細の F1 / F3 / F4
        (Win::Detail, "view" | "perKey" | "stability") => {
            c.detail_toggle(what);
            (Effect::None, Value::Null)
        }
        // 記録詳細の F5: 100 位より下の順位
        (Win::Detail, "deepRank") => (Effect::None, serde_json::to_value(c.detail_deep_rank()).unwrap_or_default()),
        // 記録詳細の F6: 補足データ
        (Win::Detail, "heavy") => (c.detail_heavy(), Value::Null),
        // TOP15 の OK・Enter・Space
        (Win::Top15, "ok") => (c.top15_ok(), Value::Null),
        // 総合成績の F2: 通常 → ミス１％以内 → ノーミス
        (Win::Sougou, "f2") => {
            c.sougou_view = (c.sougou_view + 1) % 3;
            (Effect::None, Value::Null)
        }
        // 日別練習履歴: List5 (ファイル)・List2 (種目)・List4 (並び順) を選んだ
        (Win::History, "file") => {
            let today = chrono::Local::now().date_naive();
            let files = twelljr_core::history::day_files(&c.store, today);
            if let Some(&f) = arg.as_u64().and_then(|i| files.get(i as usize)) {
                c.load_day_file(f);
            }
            (Effect::None, Value::Null)
        }
        (Win::History, "filter") => {
            if let Some(i) = arg.as_u64().filter(|&i| i < 5) {
                c.history_filter = i as usize;
                c.settings.history_all = i == 0;
                c.save_settings();
            }
            (Effect::None, Value::Null)
        }
        (Win::History, "sort") => {
            if let Some(i) = arg.as_u64().filter(|&i| i < 3) {
                c.settings.history_sort = i as u8;
                c.save_settings();
            }
            (Effect::None, Value::Null)
        }
        // 月別起動履歴: List2 (並び順)・List4 (月) を選んだ
        (Win::Sessions, "sort") => {
            if let Some(i) = arg.as_u64().filter(|&i| i < 5) {
                c.settings.boot_sort = i as u8;
                c.save_settings();
            }
            (Effect::None, Value::Null)
        }
        (Win::Sessions, "month") => {
            let months = twelljr_core::history::boot_months(&c.store, chrono::Local::now().date_naive());
            if let Some(&m) = arg.as_u64().and_then(|i| months.get(i as usize)) {
                c.boot_month = m;
            }
            (Effect::None, Value::Null)
        }
        // ミス制限設定の OK (frmMiss.Command1_Click / proc_513874)
        (Win::Miss, "ok") => match check_num(arg["limit"].as_str().unwrap_or(""), 2, 0.0, 99.0, MISS_RANGE) {
            Err(e) => (Effect::None, json!({ "error": e, "field": 0 })),
            Ok(v) => {
                c.settings.miss_limit = v as u32;
                c.settings.backspace_mode = arg["backspace"].as_bool().unwrap_or(false);
                c.save_settings();
                (Effect::Close(w), Value::Null)
            }
        },
        // 目標インジケーター設定の OK (frmIndicator.proc_51A780)。
        // Text1 を確かめて保存してから Text2 (原版も Text1 だけ先に g_6300A4 へ入る)
        (Win::Indicator, "ok") => {
            match check_num(arg["ahead"].as_str().unwrap_or(""), 3, 0.1, 2.0, INDICATOR_RANGE) {
                Err(e) => return (Effect::None, json!({ "error": e, "field": 0 })),
                Ok(a) => c.settings.indicator_ahead_step = (a * 10.0).round() / 10.0,
            }
            let r = match check_num(arg["behind"].as_str().unwrap_or(""), 3, 0.1, 2.0, INDICATOR_RANGE) {
                Err(e) => (Effect::None, json!({ "error": e, "field": 1 })),
                Ok(b) => {
                    c.settings.indicator_behind_step = (b * 10.0).round() / 10.0;
                    (Effect::Close(w), Value::Null)
                }
            };
            c.save_settings();
            r
        }
        // 経過タイム等表示設定の OK: 経過タイム・経過ラップタイム・経過ミス回数を「表示する / 表示しない」
        (Win::Keika, "ok") => {
            let show = |k: usize| arg["show"][k].as_bool().unwrap_or(true);
            c.settings.hide_elapsed = !show(0);
            c.settings.hide_laps = !show(1);
            c.settings.hide_misses = !show(2);
            c.save_settings();
            (Effect::Close(w), Value::Null)
        }
        // 苦手語句設定の OK: 0.01〜0.50 秒 (小数第 2 位まで)
        (Win::NigateSettei, "ok") => match twelljr_core::nigate::validate(arg["text"].as_str().unwrap_or("")) {
            Err(e) => (Effect::None, json!({ "error": e, "field": 0 })),
            Ok(v) => {
                c.settings.weak_threshold = v;
                c.save_settings();
                (Effect::Close(w), Value::Null)
            }
        },
        // 画面の幅の OK: 整数の px (WEB_WIDTH_MIN〜WEB_WIDTH_MAX)。決めると幅を固定する
        (Win::WebSize, "ok") => {
            use twelljr_core::settings::{WEB_WIDTH_MAX, WEB_WIDTH_MIN};
            let t = arg["text"].as_str().unwrap_or("").trim();
            match check_num(t, 4, WEB_WIDTH_MIN as f64, WEB_WIDTH_MAX as f64, WEB_WIDTH_RANGE) {
                Ok(v) if v.fract() == 0.0 => {
                    c.settings.web_width = v as u32;
                    c.settings.web_fit = 3;
                    c.save_settings();
                    (Effect::Close(w), Value::Null)
                }
                Ok(_) => (Effect::None, json!({ "error": WEB_WIDTH_RANGE, "field": 0 })),
                Err(e) => (Effect::None, json!({ "error": e, "field": 0 })),
            }
        }
        // ローマ字表示設定の OK: 選べるカナの表記と大文字 / 小文字
        (Win::Romaji, "ok") => {
            if let Ok(r) = serde_json::from_value(arg["romaji"].clone()) {
                c.settings.romaji = r;
            }
            c.settings.uppercase = arg["upper"].as_bool().unwrap_or(c.settings.uppercase);
            c.save_settings();
            (Effect::Close(w), Value::Null)
        }
        // 補足データの「データ取得」と数字キー (1〜9 = N 位、0 = 上位 99 の平均)
        (Win::Heavy, "fetch") => {
            c.heavy_fetch();
            (Effect::None, Value::Null)
        }
        (Win::Heavy, "compare") => {
            c.heavy_compare(arg.as_u64().unwrap_or(0) as usize);
            (Effect::None, Value::Null)
        }
        // 苦手語句練習: 行を選ぶ・リトライ・スタート・打鍵・時計
        (Win::Nigate, _) => {
            c.nigate_act(what, arg);
            (Effect::None, Value::Null)
        }
        // その他の設定の OK
        (Win::Settings, "ok") => {
            c.settings.save_miss_aborts = arg["saveMissAborts"].as_bool().unwrap_or(c.settings.save_miss_aborts);
            c.save_settings();
            (Effect::Close(w), Value::Null)
        }
        // その他の設定の「フォルダを開く」(デスクトップ版だけ)
        (Win::Settings, "openDir") => {
            twelljr_core::shell::open(c.store.dir());
            (Effect::None, Value::Null)
        }
        // 記録の引き継ぎ・バックアップ: 今の記録を ZIP にして渡す。{ saved: 渡した先 } か { error }
        (Win::Settings, "backupSave") => {
            let out = match c.backup_save(false) {
                Ok(p) => json!({ "saved": p }),
                Err(e) => json!({ "error": e }),
            };
            (Effect::None, out)
        }
        // 選んだ ZIP を確かめる。arg は { data: ZIP の中身の Base64 (data: URL でもよい) }
        (Win::Settings, "backupCheck") => {
            let out = match arg["data"].as_str().and_then(twelljr_core::backup::decode_base64) {
                Some(zip) => c.backup_check(&zip),
                None => json!({ "error": "ファイルを読めませんでした。" }),
            };
            (Effect::None, out)
        }
        // 確かめた ZIP で置き換える。できたら画面を閉じ、メイン画面に知らせを出す
        (Win::Settings, "backupRestore") => match c.backup_restore() {
            Ok(()) => (Effect::Close(w), Value::Null),
            Err(e) => (Effect::None, json!({ "error": e })),
        },
        (Win::Settings, "backupCancel") => {
            c.restore_pending = None;
            (Effect::None, Value::Null)
        }
        // スキンの設定: 選んだらすぐ変える (形・配色・背景のうち送られてきたものだけ)
        (Win::Skin, "set") => {
            set_look(&mut c.settings, arg);
            c.save_settings();
            (Effect::None, Value::Null)
        }
        // 音の設定: 選んでいる途中の音を (保存せずに) 一度鳴らす。arg は { which: "miss" | "type" | "lap", sound, pitch, volume }
        (Win::Sound, "play") => {
            let mut s = c.settings.clone();
            if let Some(which) = arg["which"].as_str() {
                set_sound(&mut s, which, arg);
                match which {
                    "miss" if s.miss_beep => twelljr_core::shell::beep(s.miss_sound, s.miss_tone()),
                    "type" => twelljr_core::shell::click(s.type_sound, s.type_tone()),
                    "lap" => twelljr_core::shell::lap(s.lap_sound, s.lap_tone()),
                    _ => {}
                }
            }
            (Effect::None, Value::Null)
        }
        // 音の設定の OK。arg は { miss, type, lap }、それぞれ { sound, pitch, volume }
        (Win::Sound, "ok") => {
            for which in ["miss", "type", "lap"] {
                set_sound(&mut c.settings, which, &arg[which]);
            }
            c.save_settings();
            (Effect::Close(w), Value::Null)
        }
        _ => (Effect::None, Value::Null),
    }
}

/// 音の設定の窓の中身: 音ごとに { sound, pitch, volume } と、選べる音 [id, 表示] の一覧。
/// ミスの音を出さない設定は sound = "off" (原版の「音を出さない」。音の種類は覚えておく)
fn sound_view(s: &twelljr_core::settings::Settings, w: Win) -> Value {
    use twelljr_core::sound::{LapSound, MissSound, Tone, TypeSound};
    // メニューのアクセスキー「(N)」は外す
    let name = |l: &str| l.rsplit_once('(').map_or(l, |(a, _)| a).to_string();
    let one = |id: &str, t: Tone| json!({ "sound": id, "pitch": t.pitch.id(), "volume": t.volume.id() });
    let mut miss = vec![json!(["off", name(TypeSound::Off.label())])];
    miss.extend(MissSound::ALL.iter().filter(|k| k.available()).map(|k| json!([k.id(), name(k.label())])));
    json!({
        "title": w.title(),
        "miss": one(if s.miss_beep { s.miss_sound.effective().id() } else { "off" }, s.miss_tone()),
        "type": one(s.type_sound.id(), s.type_tone()),
        "lap": one(s.lap_sound.id(), s.lap_tone()),
        "sounds": {
            "miss": miss,
            "type": TypeSound::ALL.iter().map(|k| json!([k.id(), name(k.label())])).collect::<Vec<_>>(),
            "lap": LapSound::ALL.iter().map(|k| json!([k.id(), name(k.label())])).collect::<Vec<_>>(),
        },
        // 高さも大きさも変えられない音 (OS の警告音)
        "fixed": MissSound::ALL.iter().filter(|k| k.available() && k.wav(Tone::NORMAL).is_none()).map(|k| k.id()).collect::<Vec<_>>(),
    })
}

/// 音の設定の値 (which = "miss" | "type" | "lap" の { sound, pitch, volume }) を設定に入れる。知らない id や欠けた値はそのまま。
/// ミスの音の "off" は「音を出さない」(種類は変えない)
fn set_sound(s: &mut twelljr_core::settings::Settings, which: &str, arg: &Value) {
    use twelljr_core::sound::{LapSound, Level, MissSound, TypeSound};
    let id = arg["sound"].as_str().unwrap_or("");
    let level = |k: &str| arg[k].as_str().and_then(Level::from_id);
    let (pitch, volume) = match which {
        "miss" => {
            if id == "off" {
                s.miss_beep = false;
            } else if let Some(k) = MissSound::from_id(id) {
                s.miss_sound = k;
                s.miss_beep = true;
            }
            (&mut s.miss_pitch, &mut s.miss_volume)
        }
        "type" => {
            if let Some(k) = TypeSound::from_id(id) {
                s.type_sound = k;
            }
            (&mut s.type_pitch, &mut s.type_volume)
        }
        "lap" => {
            if let Some(k) = LapSound::from_id(id) {
                s.lap_sound = k;
            }
            (&mut s.lap_pitch, &mut s.lap_volume)
        }
        _ => return,
    };
    if let Some(p) = level("pitch") {
        *pitch = p;
    }
    if let Some(v) = level("volume") {
        *volume = v;
    }
}

#[cfg(test)]
mod sound_tests {
    use super::*;
    use twelljr_core::settings::Settings;
    use twelljr_core::sound::{LapSound, Level, MissSound, Tone, TypeSound};

    #[test]
    fn sound_view_and_set() {
        let mut s = Settings::default();
        let v = sound_view(&s, Win::Sound);
        assert_eq!(v["miss"], json!({ "sound": "pi", "pitch": "normal", "volume": "normal" }));
        assert_eq!(v["sounds"]["miss"][0], json!(["off", "鳴らさない"]));
        assert_eq!(v["sounds"]["lap"][1], json!(["chime", "チャイム"]));
        assert_eq!(v["sounds"]["miss"][2], json!(["pi", "Default"]));
        set_sound(&mut s, "lap", &json!({ "sound": "bell", "pitch": "very_high", "volume": "low" }));
        assert_eq!(s.lap_sound, LapSound::Bell);
        assert_eq!(s.lap_tone(), Tone { pitch: Level::VeryHigh, volume: Level::Low });
        set_sound(&mut s, "type", &json!({ "sound": "wood", "pitch": "low" }));
        assert_eq!(s.type_sound, TypeSound::Wood);
        assert_eq!(s.type_tone(), Tone { pitch: Level::Low, volume: Level::Normal });
        // ミスの音の「鳴らさない」は音を出さない設定にし、種類は覚えておく
        set_sound(&mut s, "miss", &json!({ "sound": "dose" }));
        set_sound(&mut s, "miss", &json!({ "sound": "off", "volume": "very_low" }));
        assert!(!s.miss_beep);
        assert_eq!(s.miss_sound, MissSound::Dose);
        assert_eq!(s.miss_volume, Level::VeryLow);
        assert_eq!(sound_view(&s, Win::Sound)["miss"]["sound"], "off");
        // 知らない id は変えない
        set_sound(&mut s, "lap", &json!({ "sound": "nothing", "pitch": "nothing" }));
        assert_eq!(s.lap_sound, LapSound::Bell);
        assert_eq!(s.lap_pitch, Level::VeryHigh);
    }
}

/// スキンの設定の値を設定に入れる。配色・背景の id は画面側が決めるので、長すぎるものだけ捨てる
fn set_look(s: &mut twelljr_core::settings::Settings, arg: &Value) {
    if let Some(k) = arg["skin"].as_str().and_then(Skin::from_id) {
        s.skin = k;
    }
    let id = |k: &str| arg[k].as_str().filter(|v| v.len() <= 64).map(str::to_string);
    if let Some(p) = id("palette") {
        s.palette = p;
    }
    if let Some(b) = id("pageBg") {
        s.page_bg = b;
    }
}

/// 設定ダイアログの数値欄の検査 (frmMiss.proc_513874 / frmIndicator.proc_51A780):
/// 文字数が多過ぎる・空・範囲外ならエラー。数値でなければ「数値を入れてください。」
pub fn check_num(t: &str, max_len: usize, lo: f64, hi: f64, range_msg: &'static str) -> Result<f64, &'static str> {
    let n = t.chars().count();
    match t.trim().parse::<f64>().ok().filter(|v| v.is_finite()) {
        None => Err("数値を入れてください。"),
        Some(v) if n > max_len || n < 1 || v < lo || v > hi => Err(range_msg),
        Some(v) => Ok(v),
    }
}

pub const INDICATOR_RANGE: &str = "0.1秒 ～ 2.0秒（小数点第１位まで）の間で設定してください。";
pub const MISS_RANGE: &str = "0回 ～ 99回の間で設定してください。";
pub const WEB_WIDTH_RANGE: &str = "400px ～ 3840px（整数）の間で設定してください。";

#[cfg(test)]
mod check_num_tests {
    use super::*;

    #[test]
    fn check_num_like_original() {
        assert_eq!(check_num("99", 2, 0.0, 99.0, MISS_RANGE), Ok(99.0));
        assert_eq!(check_num("100", 2, 0.0, 99.0, MISS_RANGE), Err(MISS_RANGE));
        assert_eq!(check_num("ab", 2, 0.0, 99.0, MISS_RANGE), Err("数値を入れてください。"));
        assert_eq!(check_num("", 2, 0.0, 99.0, MISS_RANGE), Err("数値を入れてください。"));
        assert_eq!(check_num("0.5", 3, 0.1, 2.0, INDICATOR_RANGE), Ok(0.5));
        // 3 文字を超える (小数第 2 位) は範囲外の扱い
        assert_eq!(check_num("0.55", 3, 0.1, 2.0, INDICATOR_RANGE), Err(INDICATOR_RANGE));
        assert_eq!(check_num("2.1", 3, 0.1, 2.0, INDICATOR_RANGE), Err(INDICATOR_RANGE));
    }

    #[test]
    fn web_size_ok_fixes_width() {
        let d = std::env::temp_dir().join(format!("twelljr-web-size-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut c = Core::new(d.clone());
        let ok = |c: &mut Core, t: &str| act(c, Win::WebSize, "ok", &json!({ "text": t })).1;
        // 範囲外・小数・数値でないものは窓を閉じずにエラー
        assert_eq!(ok(&mut c, "300")["error"], WEB_WIDTH_RANGE);
        assert_eq!(ok(&mut c, "3841")["error"], WEB_WIDTH_RANGE);
        assert_eq!(ok(&mut c, "1000.5")["error"], WEB_WIDTH_RANGE);
        assert_eq!(ok(&mut c, "abc")["error"], "数値を入れてください。");
        assert_eq!(c.settings.web_fit, 0);
        assert_eq!(ok(&mut c, " 1100 "), Value::Null);
        assert_eq!((c.settings.web_fit, c.settings.web_width), (3, 1100));
        let _ = std::fs::remove_dir_all(&d);
    }
}

/// 記録詳細 (FormD)
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailView {
    title: String,
    external: bool,
    /// 記録がない (まだ一度も完走していない) ときは None
    data: Option<Data>,
    upper: bool,
    mode_color: String,
    /// [F1] 0 = 語句, 1 = グラフ, 2 = 速度メーター
    view: u8,
    /// [F3] 平均を 秒/打 で出す
    per_key: bool,
    /// [F4] 安定度を出す
    stability: bool,
    /// [F6] 補足データを開ける (日別履歴が 30 日分以上・完走 100 回以上)
    can_heavy: bool,
    /// レベル表 (この秒数未満, レベル)。グラフの位置ごとのレベルを画面側で引く
    levels: &'static [(f64, &'static str)],
}

/// 記録詳細の集計は重いので、記録・種類・大文字の設定が変わったときだけ作り直す
pub type DetailKey = (chrono::NaiveDateTime, u64, Mode, bool, Kind);

fn detail(c: &mut Core) -> DetailView {
    let kind = c.detail_kind;
    let external = kind == Kind::External;
    let upper = c.settings.uppercase;
    let key = c.detail.as_ref().map(|r| (r.date, r.time.unwrap_or(0.0).to_bits(), r.mode, upper, kind));
    if c.detail_cache.as_ref().map(|x| x.0) != key {
        c.detail_cache = key.and_then(|k| {
            let r = c.detail.as_ref()?;
            let mut d = Data::new(r, &c.store, upper, external)?;
            // 前回・最高 (と完走直後) は保存した時点の順位を出す。ノーミス・1-4ミスは今の上位 100 から探す
            // (FormD.Form_Load: g_6300C8 < 2 なら m8844 + 1、それ以外は TimeXXX.log をタイムで検索)
            if let Some(rk) = r.rank_at
                && matches!(kind, Kind::Auto | Kind::Last | Kind::Best | Kind::External)
            {
                d.rank = (rk < 100).then_some(rk as usize + 1);
            }
            Some((k, d))
        });
    }
    let mode = c.detail.as_ref().map_or(c.mode, |r| r.mode);
    let s = &c.settings;
    DetailView {
        title: kind.title(mode),
        external,
        data: c.detail_cache.as_ref().map(|x| x.1.clone()),
        upper,
        mode_color: romaji_color(mode),
        view: s.detail_view % 3,
        per_key: s.detail_per_key,
        stability: s.detail_stability,
        can_heavy: !external && twelljr_core::heavy::can_open(&c.store, mode),
        levels: &stats::LEVELS,
    }
}

/// TOP15 (FormT)。表示の切り替え (F1 / F2 / F3) とアニメーションは画面側でする
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Top15View {
    title: &'static str,
    mode_label: &'static str,
    mode_color: String,
    /// lblJuni: 15 行ぶんの順位 (同タイムは同じ順位)
    juni: Vec<usize>,
    rows: Vec<Top15Row>,
    /// 今回の記録の行 (赤くしてアニメーションする)
    new_row: Option<usize>,
    /// 下段: TOP Lap 10 / Top Speed 10 / Worst Speed 10 / First Speed 10
    bottoms: Vec<Bottom>,
    /// Possible (TOP Lap 1〜8 位の合計) とそのレベル
    possible: Option<(String, String, Font)>,
    /// Label12
    score: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Top15Row {
    name: String,
    /// "#00.0" のタイムとスピード (F1)
    time: String,
    speed: String,
    /// ツールチップ (タイムの 3 桁)
    time_tip: String,
    level: &'static str,
    level_font: Font,
    laps: Vec<Top15Lap>,
    misses: u32,
    date: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Top15Lap {
    text: String,
    /// F1: ラップ × 8 のレベル
    level: &'static str,
    level_font: Font,
    tip: String,
    /// TOP Lap 10 に入っているラップは下線
    under: bool,
}

/// 下段の 1 つの表示
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Bottom {
    title: &'static str,
    caps: Vec<String>,
    /// Label2: 同じ値が続くときは同じ番号
    nums: Vec<String>,
    /// F3: レベル表示 (First Speed 10 にはない)
    levels: Option<Vec<(String, Font)>>,
    /// 赤くする位置 (今回の記録)
    red: Vec<bool>,
}

fn top15(c: &Core) -> Top15View {
    let mode = c.mode;
    let tb = Table::new(&c.store, mode, c.top15_from_trial);
    let mut juni = Vec::with_capacity(15);
    for row in 0..15 {
        let same = row > 0
            && matches!((tb.rows.get(row - 1), tb.rows.get(row)), (Some(a), Some(b)) if stats::ms(a.time) == stats::ms(b.time));
        juni.push(if same { juni[row - 1] } else { row + 1 });
    }
    let in_top10 = |l: f64| tb.laps.iter().take(10).any(|&x| x == l);
    let rows = tb
        .rows
        .iter()
        .map(|r| Top15Row {
            name: r.name.clone(),
            time: format!("{:0>4}", stats::vb_fixed(r.time, 1)),
            speed: format!("{:0>4}", stats::vb_fixed(24000.0 / r.time, 1)),
            time_tip: format!("{:06.3}", r.time),
            level: stats::level(r.time),
            level_font: stats::level_font(r.time),
            laps: r
                .laps
                .iter()
                .take(8)
                .map(|&l| Top15Lap {
                    text: stats::vb_fixed(l, 1),
                    level: stats::level(l * 8.0),
                    level_font: stats::level_font(l * 8.0),
                    tip: format!("{l:.3}"),
                    under: in_top10(l),
                })
                .collect(),
            misses: r.misses,
            date: r.date.clone(),
        })
        .collect();
    let lap_red = tb.lap_red();
    let views = [LapView::TopLap, LapView::TopSpeed, LapView::WorstSpeed, LapView::FirstSpeed];
    let bottoms = views
        .into_iter()
        .map(|v| {
            let caps: Vec<String> = (0..10).map(|i| tb.lap_caption(v, i)).collect();
            let mut nums = vec![String::from("1")];
            for i in 1..10 {
                let tie = caps[i - 1] == caps[i] && caps[i] != "-    " && !caps[i].is_empty();
                nums.push(if tie { nums[i - 1].clone() } else { (i + 1).to_string() });
            }
            let new = match v {
                LapView::TopLap => None,
                LapView::TopSpeed => tb.top_speed.new,
                LapView::WorstSpeed => tb.worst_speed.new,
                LapView::FirstSpeed => tb.first.new,
            };
            let red = (0..10).map(|i| if v == LapView::TopLap { lap_red[i] } else { new == Some(i) }).collect();
            let levels = (v != LapView::FirstSpeed).then(|| (0..10).filter_map(|i| tb.lap_level(v, i)).collect());
            Bottom { title: v.title(), caps, nums, levels, red }
        })
        .collect();
    Top15View {
        title: "タイプウェル国語Ｒ",
        mode_label: mode.label(),
        mode_color: romaji_color(mode),
        juni,
        rows,
        new_row: tb.new_row,
        bottoms,
        possible: tb.possible().map(|p| (format!("{p:.3}"), stats::level(p).to_string(), stats::level_font(p))),
        score: tb.score(mode),
    }
}

/// 総合成績 (frmSougou)。計算は core の sougou::Summary
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SougouView {
    title: &'static str,
    /// Frame2 / Frame1 の見出し
    modes_caption: &'static str,
    total_caption: &'static str,
    cells: Vec<SougouCell>,
    total: i64,
    /// Label13: いちばん新しい日付
    latest: String,
    band: SougouBand,
    /// Label11: 0 = Machine … 3 = Amateur
    class: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SougouCell {
    name: &'static str,
    color: String,
    time: String,
    level: &'static str,
    level_font: Font,
    point: String,
    date: String,
}

/// 総合レベルの欄
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum SougouBand {
    /// Label10 の文 (ZS に届いた・まだ全モードの記録がない)
    Text { text: &'static str },
    /// 帯: 一つ上・一つ下のレベル、今のレベル、▼ の位置 (0〜1)、上のレベルまであと
    Band { upper: (&'static str, Font), lower: (&'static str, Font), level: (&'static str, Font), left_box: bool, marker: Option<f64>, rest: i64 },
}

/// 2 文字のレベルは ＭＳ ゴシック、1 文字と「-」は ＭＳ Ｐゴシック
fn band_font(s: &str) -> Font {
    if s.len() >= 2 { Font::Gothic } else { Font::PGothic }
}

fn sougou(c: &Core) -> SougouView {
    use twelljr_core::sougou::Summary;
    let view = c.sougou_view;
    let sum = Summary::new(&c.store, view);
    let names = ["基本常用語", "カタカナ語", "漢　字", "慣用句・ことわざ"];
    let cells = Mode::ALL
        .iter()
        .enumerate()
        .map(|(i, &m)| {
            let cell = &sum.cells[i];
            let ok = cell.time.is_some_and(|t| t > 0.0 && t < 999.0);
            let (time, level, level_font) = match cell.time {
                Some(t) if ok => {
                    let (lv, f) = if cell.point.is_some_and(|p| p > 0) { (stats::level(t), stats::level_font(t)) } else { ("-", Font::PGothic) };
                    (format!("{t:.3}"), lv, f)
                }
                _ => ("- ".to_string(), "-", Font::PGothic),
            };
            SougouCell {
                name: names[i],
                color: romaji_color(m),
                time,
                level,
                level_font,
                point: cell.point.map_or_else(|| "- ".into(), |p| p.to_string()),
                date: if ok { cell.date.clone() } else { "-".into() },
            }
        })
        .collect();
    let band = match (sum.level, sum.remaining()) {
        (Some("ZS"), _) => SougouBand::Text { text: "レベルＺＳに到達しました！あなたは人間ではありません。" },
        (Some(lv), Some((b, rest, pos))) => SougouBand::Band {
            upper: (b.1, band_font(b.1)),
            lower: (b.2, band_font(b.2)),
            level: (lv, band_font(lv)),
            // ▼ が右寄り (あと半分以上) なら左の枠、そうでなければ右の枠
            left_box: pos.is_some_and(|p| p > 0.5),
            marker: pos,
            rest,
        },
        _ => SougouBand::Text { text: "総合レベルを表示するには、すべてのモードで記録を出す必要があります。" },
    };
    let (title, modes_caption, total_caption) = match view {
        0 => ("タイプウェル国語Ｒ　　総合成績", "各モードの成績", "総合成績"),
        1 => ("タイプウェル国語Ｒ　　ミス１％以内総合成績", "各モードのミス１％以内成績", "ミス１％以内総合成績"),
        _ => ("タイプウェル国語Ｒ　　ノーミス総合成績", "各モードのノーミス成績", "ノーミス総合成績"),
    };
    SougouView { title, modes_caption, total_caption, cells, total: sum.total, latest: sum.latest.clone(), class: sum.class(), band }
}

/// 練習実績 (frmRireki)。ページ送り (F1〜F4) は画面側でする
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RirekiView {
    title: &'static str,
    /// 新しい日から最大 360 日
    days: Vec<RirekiDay>,
    n_days: usize,
    counts: [usize; 4],
    total: usize,
    pages: isize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RirekiDay {
    date: String,
    cells: Vec<Option<RirekiCell>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RirekiCell {
    time: String,
    level: &'static str,
    level_font: Font,
    n: usize,
    /// その日に TOP1 を更新していれば青、最後に更新した日は赤
    color: &'static str,
}

fn rireki(c: &Core) -> RirekiView {
    let log = twelljr_core::history::PastLog::new(&c.store);
    let days = log
        .days
        .iter()
        .enumerate()
        .map(|(i, d)| RirekiDay {
            date: d.date.format("%y.%m.%d").to_string(),
            cells: (0..4)
                .map(|k| {
                    let (t, n, rec) = d.cells[k].filter(|c| c.0 > 0.0)?;
                    let color = if !rec {
                        "black"
                    } else if log.last_rec[k] == Some(i) {
                        "red"
                    } else {
                        "blue"
                    };
                    Some(RirekiCell { time: stats::vb_fixed(t, 3), level: stats::level(t), level_font: stats::level_font(t), n, color })
                })
                .collect(),
        })
        .collect();
    RirekiView {
        title: "タイプウェル国語Ｒ　　練習実績",
        days,
        n_days: log.n_days,
        counts: log.counts,
        total: log.counts.iter().sum(),
        pages: log.pages(),
    }
}

/// 日別練習履歴 (frmAllRireki)。一覧は core の history::listing。選んでいる行・「?」の説明は画面側
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllRirekiView {
    title: String,
    /// 種目の色 (全種目は黒)
    mode_color: String,
    /// List5: 日別履歴ファイル (新しい順)
    files: Vec<String>,
    /// 開いているファイルの List5 での位置
    file: Option<usize>,
    filter: usize,
    sort: usize,
    /// List1 の行
    list: Vec<String>,
    /// List1 の行ごとの記録 (Record No. と、ファイルの 1 行を切り出したもの)
    rows: Vec<(usize, twelljr_core::history::Line)>,
    total: usize,
    /// Average の欄。None なら全部「   -  」
    avg: Option<[String; 11]>,
}

fn all_rireki(c: &Core) -> Option<AllRirekiView> {
    use twelljr_core::history::{day_files, listing};
    const FILTER_TITLE: [&str; 5] = ["全種目", "基本常用語", "カタカナ語", "漢字", "慣用句・ことわざ"];
    const SORTS: [&str; 3] = ["時刻昇順", "時刻降順", "タイム順"];
    let (f, lines) = c.history.as_ref()?;
    let today = chrono::Local::now().date_naive();
    let files = day_files(&c.store, today);
    let filter = c.history_filter.min(4);
    let sort = (c.settings.history_sort as usize).min(2);
    let lst = listing(lines, filter, sort, f.escape);
    Some(AllRirekiView {
        title: format!("日別練習履歴 - {}{}{}リスト", f.title(), FILTER_TITLE[filter], SORTS[sort]),
        mode_color: if filter == 0 { "#000000".into() } else { romaji_color(Mode::ALL[filter - 1]) },
        file: files.iter().position(|x| x == f),
        files: files.iter().map(|f| f.label()).collect(),
        filter,
        sort,
        list: lst.text,
        rows: lst.order.iter().map(|&i| (i + 1, lines[i].clone())).collect(),
        total: lines.len(),
        avg: lst.avg,
    })
}

/// 月別起動履歴 (frmKidou)。行は core の history::boot_rows (終了済みのセッションから作る。今の起動は出さない)
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KidouView {
    title: String,
    /// List1 の行 (並び順どおり)
    list: Vec<String>,
    sort: usize,
    /// List4: 月 ("2612log")
    months: Vec<String>,
    month: Option<usize>,
    /// 集計 (Label5(0..=8))
    stats: [String; 9],
}

fn kidou(c: &Core) -> KidouView {
    use twelljr_core::history::{boot_months, boot_order, boot_rows, boot_stats};
    const BOOT_TITLE: [&str; 5] = ["日付昇順", "日付降順", "使用時間順", "打切回数順", "Esc回数順"];
    let months = boot_months(&c.store, chrono::Local::now().date_naive());
    let sort = (c.settings.boot_sort as usize).min(4);
    let rows = boot_rows(&c.store, c.boot_month);
    let (y, m) = c.boot_month;
    KidouView {
        title: format!("月別起動履歴\u{3000}-\u{3000}{:02}{:02}{}", y % 100, m, BOOT_TITLE[sort]),
        list: boot_order(&rows, sort).iter().map(|&i| rows[i].text()).collect(),
        sort,
        month: months.iter().position(|&x| x == c.boot_month),
        months: months.iter().map(|(y, m)| format!("{:02}{:02}log", y % 100, m)).collect(),
        stats: boot_stats(&rows),
    }
}

/// キーのガイド (KeyGuid)。練習中は打鍵ごとに "trial-now" でも次のキーが届く
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyGuideView {
    title: &'static str,
    /// ミスした文字だけガイドする
    miss_only: bool,
    /// 点けるキーの文字 (計測中でなければ None)
    next: Option<char>,
    /// BS モードでミスして BackSpace を待っている (BS キーも点ける)
    need_bs: bool,
}

fn key_guide(c: &Core) -> KeyGuideView {
    use crate::state::Phase;
    let running = c.trial.as_ref().filter(|_| c.phase == Phase::Running);
    let need_bs = running.is_some_and(|t| t.waiting_backspace());
    let miss_only = c.settings.key_guide_miss_only;
    // Form_KeyPress: ミスだけガイドなら、ミスしたとき (BS 待ちを含む) だけ点ける
    let next = running.filter(|t| !miss_only || t.cur_missed || need_bs).and_then(|t| t.next_char());
    KeyGuideView { title: "キーのガイド", miss_only, next, need_bs }
}

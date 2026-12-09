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
struct Look {
    skin: Skin,
    font_set: u8,
    zoom: f32,
}

/// 窓の中身。その窓の画面がまだないときは None (仮の画面が窓のタイトルだけを出す)
pub fn screen(c: &mut Core, w: Win) -> Option<Value> {
    let body = match w {
        Win::Detail => serde_json::to_value(detail(c)).ok()?,
        Win::Top15 => serde_json::to_value(top15(c)).ok()?,
        _ => Value::Null,
    };
    let s = &c.settings;
    let look = Look { skin: s.skin, font_set: s.font_set, zoom: s.zoom.clamp(0.9, 3.0) };
    Some(json!({ "look": look, "body": body }))
}

/// 別の画面での操作。what は操作の名前、arg はその引数 (なければ null)。
/// 状態を変えたあとにしてほしいことと、画面へ返す値 (なければ null) を返す
pub fn act(c: &mut Core, w: Win, what: &str, arg: &Value) -> (Effect, Value) {
    let _ = arg;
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
        _ => (Effect::None, Value::Null),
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

//! One-shot previews for the native settings windows. The hosts supply a
//! local playback clock. Nothing here reads or changes the desktop cat.
use inkstep_core::{
    art::Clip::{self, *},
    NO_CIRCLE, NO_EDGE, NO_PET, NO_ROLL, NO_SHAKE, NO_TAP,
};

#[derive(Clone, Copy)]
pub(crate) struct Action {
    pub(crate) title: &'static str,
    pub(crate) hint: &'static str,
    pub(crate) disable: u32,
    pub(crate) duration: f64,
    clip: Clip,
}

impl Action {
    pub(crate) fn playful_only(self) -> bool {
        !matches!(self.clip, Paw | Settle)
    }
}

const fn action(
    clip: Clip,
    duration: f64,
    disable: u32,
    title: &'static str,
    hint: &'static str,
) -> Action {
    Action {
        title,
        hint,
        disable,
        duration,
        clip,
    }
}

// The first six entries also drive the individual gesture switches. Store
// the engine bit with its hint so the two native menus cannot drift apart.
pub(crate) static ACTIONS: [Action; 15] = [
    action(
        Pet,
        1.18,
        NO_PET,
        "討摸摸",
        "等牠坐好，慢慢靠近一小段再停半秒",
    ),
    action(Paw, 0.39, NO_TAP, "揮爪", "輕點左鍵或右鍵換爪，點中鍵跳起"),
    action(Roll, 0.76, NO_ROLL, "翻滾", "輕捲一下滾輪，然後停住"),
    action(
        ChaseTail,
        1.64,
        NO_CIRCLE,
        "追尾巴",
        "用一秒畫個小圓，回到起點",
    ),
    action(
        Dizzy,
        1.37,
        NO_SHAKE,
        "暈頭轉圈",
        "快速左右大幅晃動滑鼠，來回三次",
    ),
    action(
        EdgePeek,
        1.35,
        NO_EDGE,
        "貼邊探頭",
        "在畫面左邊或右邊的中段停一秒",
    ),
    action(Settle, 0.30, 0, "回頭坐下", "移動後停一下，牠會轉身坐好"),
    action(Hunt, 1.28, 0, "狩獵", "快速甩動滑鼠後急停，等牠撲上來"),
    action(ShakePaw, 0.95, 0, "甩甩腳", "讓牠跑一小段再停，偶爾會甩腳"),
    action(Wash, 2.60, 0, "洗臉", "停留約四秒，牠偶爾會抬爪洗臉"),
    action(Peek, 1.40, 0, "歪頭", "停留約四秒，牠有時會歪頭看你"),
    action(Knead, 2.50, 0, "踩奶", "停留約四秒，有機會看到牠輪流踩爪"),
    action(Loaf, 0.95, 0, "貓麵包", "停留約四秒，牠偶爾會把前腳藏起來"),
    action(Yawn, 1.82, 0, "打哈欠", "停留約四秒，牠有時會打個哈欠"),
    action(
        Drowse,
        1.05,
        0,
        "睡眼惺忪",
        "停約十一秒等牠睡著，再微微挪動滑鼠",
    ),
];

pub(crate) fn sample(index: usize, seconds: f64) -> u32 {
    let Some(a) = ACTIONS.get(index) else {
        return Sit.sprite(0, 0, false);
    };
    // Clip::sprite wraps at the end of a loop. A one-shot should hold its
    // final pose instead, even if the host delivered its last tick late.
    let frames = a.clip.frames();
    let frame = (seconds.max(0.) / a.duration * f64::from(frames)) as u32;
    let heading = if a.clip == Settle { 4 } else { 0 };
    a.clip.sprite(heading, frame.min(frames - 1), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_and_captions_match_the_native_layout() {
        let bits = [NO_PET, NO_TAP, NO_ROLL, NO_CIRCLE, NO_SHAKE, NO_EDGE];
        for (i, action) in ACTIONS.iter().enumerate() {
            assert_eq!(action.playful_only(), !matches!(i, 1 | 6));
            assert_eq!(action.disable, bits.get(i).copied().unwrap_or(0));
            assert!(action.duration.is_finite() && action.duration > 0.);
            for text in [action.title, action.hint] {
                assert!((1..=24).contains(&text.chars().count()));
                assert!(!text.chars().any(char::is_control));
            }
        }
    }

    #[test]
    fn previews_advance_once_and_hold_the_last_pose() {
        for (i, a) in ACTIONS.iter().enumerate() {
            let frames = a.clip.frames();
            let heading = if a.clip == Settle { 4 } else { 0 };
            let first = a.clip.sprite(heading, 0, false);
            for t in [f64::NEG_INFINITY, -0.1, 0., f64::NAN] {
                assert_eq!(sample(i, t), first);
            }
            for frame in 0..frames {
                let t = a.duration * (f64::from(frame) + 0.5) / f64::from(frames);
                assert_eq!(sample(i, t), first + frame);
            }
            for t in [a.duration, a.duration + 0.01, f64::INFINITY] {
                assert_eq!(sample(i, t), first + frames - 1);
            }
        }
        assert_eq!(sample(usize::MAX, 0.), Sit.sprite(0, 0, false));
    }
}

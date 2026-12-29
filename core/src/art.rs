//! Sprite ABI shared by Inkstep and its offline animation studio.
//! Headings start facing the viewer and increase towards screen right
//! (0 faces the viewer, 4 faces right, 8 faces away, 12 faces left).
pub const SIDE: usize = 160;
pub const MIRROR: u32 = 1 << 30;
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[repr(u8)]
pub enum Clip {
    Stand,
    Walk,
    Run,
    Brake,
    Sit,
    Paw,
    Pounce,
    Roll,
    Stretch,
    Wash,
    Sleep,
    Dizzy,
    Peek,
    CurlUp,
    OtherPaw,
    Settle,
    Pet,
    Drowse,
    Knead,
    Loaf,
    Hunt,
    EdgePeek,
    Yawn,
    ShakePaw,
    ChaseTail,
}
use Clip::*;
pub const CLIPS: [Clip; 25] = [
    Stand, Walk, Run, Brake, Sit, Paw, Pounce, Roll, Stretch, Wash, Sleep, Dizzy, Peek, CurlUp,
    OtherPaw, Settle, Pet, Drowse, Knead, Loaf, Hunt, EdgePeek, Yawn, ShakePaw, ChaseTail,
];
impl Clip {
    pub const fn frames(self) -> u32 {
        match self {
            Stand => 5,
            Walk => 16,
            Run => 12,
            Brake => 6,
            Sit => 32,
            Paw | OtherPaw => 12,
            Pounce => 20,
            Roll => 20,
            Stretch => 40,
            Wash => 40,
            Sleep => 24,
            Dizzy => 32,
            Peek => 20,
            CurlUp => 16,
            Settle => 10,
            Pet | EdgePeek => 24,
            Drowse | Loaf | ShakePaw => 20,
            Knead => 40,
            Hunt => 32,
            Yawn => 28,
            ChaseTail => 48,
        }
    }
    pub const fn directions(self) -> u32 {
        match self {
            Stand | Walk | Run | Brake | Settle => 9,
            _ => 1,
        }
    }
    pub fn sprite(self, heading: i32, frame: u32, flip: bool) -> u32 {
        let mut index = 0;
        for c in CLIPS {
            if c == self {
                break;
            }
            index += c.frames() * c.directions();
        }
        let d = if self.directions() > 1 {
            heading.rem_euclid(16) as u32
        } else {
            0
        };
        index += d.min(16 - d) * self.frames() + frame % self.frames();
        if (d > 8) ^ flip {
            index | MIRROR
        } else {
            index
        }
    }
}

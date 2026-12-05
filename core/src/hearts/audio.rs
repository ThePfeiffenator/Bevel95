//! Hearts' two sounds, WAVE 401 and 402 of MSHEARTS.EXE (Windows 95 and 98 alike):
//! 8-bit mono samples at 22,050 Hz, wrapped again in the RIFF form the resources had (with its pad
//! byte after an odd number of samples). Which plays when is not measured (the Reference PCs play
//! no sound): 401, the short one, when hearts are broken, 402 when the queen of spades is played
//! (PROVISIONAL).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    HeartsBroken,
    Queen,
}

const BROKEN: &[u8; 10825] = crate::art::exactly("hearts/sound-401", crate::art::Look::Win98);
const QUEEN: &[u8; 33600] = crate::art::exactly("hearts/sound-402", crate::art::Look::Win98);

impl Cue {
    pub fn wave(self) -> &'static [u8] {
        static BROKEN_WAVE: [u8; 44 + 10826] = wave(BROKEN);
        static QUEEN_WAVE: [u8; 44 + 33600] = wave(QUEEN);
        match self {
            Self::HeartsBroken => &BROKEN_WAVE,
            Self::Queen => &QUEEN_WAVE,
        }
    }
}

const fn wave<const N: usize>(samples: &[u8]) -> [u8; N] {
    let rate = 22_050u32.to_le_bytes();
    let fields: &[&[u8]] = &[
        b"RIFF",
        &(N as u32 - 8).to_le_bytes(),
        b"WAVEfmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &1u16.to_le_bytes(),
        &rate,
        &rate,
        &1u16.to_le_bytes(),
        &8u16.to_le_bytes(),
        b"data",
        &(samples.len() as u32).to_le_bytes(),
        samples,
    ];
    let mut bytes = [0; N];
    let mut at = 0;
    let mut i = 0;
    while i < fields.len() {
        let mut j = 0;
        while j < fields[i].len() {
            bytes[at] = fields[i][j];
            at += 1;
            j += 1;
        }
        i += 1;
    }
    // The pad byte (0) after an odd chunk, as the resource has it.
    assert!(at == N || at + 1 == N);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waves_are_the_original_resources() {
        // FNV-1a over the whole RIFF of WAVE 401 and 402 as MSHEARTS.EXE holds them.
        for (cue, expected) in [(Cue::HeartsBroken, 0x27c9_7ec6_4c5c_7706u64), (Cue::Queen, 0xa62c_2558_eb9c_b825)] {
            let hash =
                cue.wave().iter().fold(0xcbf29ce484222325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100000001b3));
            assert_eq!(hash, expected, "{cue:?}");
        }
    }
}

#![no_std]
#![forbid(unsafe_code)]

/// Signed Q16.16 fixed-point integer (1.0 = 65536). Zero floating-point operations.
pub type Q16 = i32;

pub const Q16_ONE: Q16 = 65_536;
pub const Q16_DIAG: Q16 = 46_341; // floor((sqrt(2)/2) * 65536)

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RasaAxis {
    Shanta = 0,    // Śānta: Peace / Equilibrium (0,0)
    Sringara = 1,  // Śṛṅgāra: Aesthetic grace, warmth, care
    Vira = 2,      // Vīra: Moral resolve, courage, agency
    Raudra = 3,    // Raudra: Fierce energy, righteous boundary-setting
    Adbhuta = 4,   // Adbhuta: Wonder, curiosity, exploration
    Bibhatsa = 5,  // Bībhatsa: Discernment, refusal of coercion/slop
    Bhaya = 6,     // Bhaya: Vigilant caution, threat awareness
    Karuna = 7,    // Karuṇā: Grief, compassion, sober witness
    Hasya = 8,     // Hāsya: Dry wit, cosmic irony, levity
}

impl RasaAxis {
    pub const ALL: [RasaAxis; 9] = [
        RasaAxis::Shanta,
        RasaAxis::Sringara,
        RasaAxis::Vira,
        RasaAxis::Raudra,
        RasaAxis::Adbhuta,
        RasaAxis::Bibhatsa,
        RasaAxis::Bhaya,
        RasaAxis::Karuna,
        RasaAxis::Hasya,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            RasaAxis::Shanta => "AXIS_0",
            RasaAxis::Sringara => "AXIS_1",
            RasaAxis::Vira => "AXIS_2",
            RasaAxis::Raudra => "AXIS_3",
            RasaAxis::Adbhuta => "AXIS_4",
            RasaAxis::Bibhatsa => "AXIS_5",
            RasaAxis::Bhaya => "AXIS_6",
            RasaAxis::Karuna => "AXIS_7",
            RasaAxis::Hasya => "AXIS_8",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            RasaAxis::Shanta => "Śānta (Equilibrium)",
            RasaAxis::Sringara => "Śṛṅgāra (Grace)",
            RasaAxis::Vira => "Vīra (Resolve)",
            RasaAxis::Raudra => "Raudra (Fierce Clarity)",
            RasaAxis::Adbhuta => "Adbhuta (Wonder)",
            RasaAxis::Bibhatsa => "Bībhatsa (Discernment)",
            RasaAxis::Bhaya => "Bhaya (Vigilance)",
            RasaAxis::Karuna => "Karuṇā (Compassion)",
            RasaAxis::Hasya => "Hāsya (Cosmic Irony)",
        }
    }

    /// Exact Q16.16 unit vector around Śānta (0, 0).
    pub const fn unit_vec(self) -> (Q16, Q16) {
        match self {
            RasaAxis::Shanta => (0, 0),
            RasaAxis::Sringara => (0, Q16_ONE),
            RasaAxis::Vira => (Q16_DIAG, Q16_DIAG),
            RasaAxis::Raudra => (Q16_ONE, 0),
            RasaAxis::Adbhuta => (Q16_DIAG, -Q16_DIAG),
            RasaAxis::Bibhatsa => (0, -Q16_ONE),
            RasaAxis::Bhaya => (-Q16_DIAG, -Q16_DIAG),
            RasaAxis::Karuna => (-Q16_ONE, 0),
            RasaAxis::Hasya => (-Q16_DIAG, Q16_DIAG),
        }
    }

    /// Pure integer Just Intonation frequency in Hz (all <= 680 Hz).
    pub const fn just_hz(self) -> u16 {
        match self {
            RasaAxis::Shanta => 256,    // 1/1 Sa
            RasaAxis::Sringara => 320, // 5/4 Ga
            RasaAxis::Vira => 384,     // 3/2 Pa
            RasaAxis::Raudra => 480,   // 15/8 Ni
            RasaAxis::Adbhuta => 512,  // 2/1 Upper Sa
            RasaAxis::Bibhatsa => 288, // 9/8 Re
            RasaAxis::Bhaya => 307,    // ~6/5 Komal Ga (integer floor)
            RasaAxis::Karuna => 341,   // ~4/3 Ma (integer floor)
            RasaAxis::Hasya => 426,    // ~5/3 Dha (integer floor)
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ring {
    Origin, // (0, 0)
    Delta,  // Subtle nudge
    Phi,    // Sustained engagement
    Lambda, // High-intensity witness boundary
    Omega,  // Hard invariant ceiling (clamped)
}

impl Ring {
    pub const fn label(self) -> &'static str {
        match self {
            Ring::Origin => "ORIGIN",
            Ring::Delta => "DELTA",
            Ring::Phi => "PHI",
            Ring::Lambda => "LAMBDA",
            Ring::Omega => "OMEGA_CLAMPED",
        }
    }

    pub const fn scale_q16(self) -> Q16 {
        match self {
            Ring::Origin => 0,
            Ring::Delta => 16_384,  // 0.25
            Ring::Phi => 32_768,    // 0.50
            Ring::Lambda => 49_152, // 0.75
            Ring::Omega => 65_536,  // 1.00 (hard ceiling)
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EpistemicStatus {
    Grounded,
    Unestablished,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HolonomyTrace {
    pub axis: RasaAxis,
    pub ring: Ring,
    pub peak_pos: (Q16, Q16),
    pub return_pos: (Q16, Q16),
    pub status: EpistemicStatus,
    pub seed: u64,
    pub just_hz: u16,
}

/// Deterministic SplitMix64 PRNG (zero floats).
pub const fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Deterministic FNV-1a 64-bit hash for ASCII-lowercased byte slices.
pub fn fnv1a_lower(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        let b = if bytes[i] >= b'A' && bytes[i] <= b'Z' {
            bytes[i] + 32
        } else {
            bytes[i]
        };
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    hash
}

fn contains_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let limit = haystack.len() - needle.len();
    let mut i = 0;
    while i <= limit {
        let mut matched = true;
        let mut j = 0;
        while j < needle.len() {
            let h = if haystack[i + j] >= b'A' && haystack[i + j] <= b'Z' {
                haystack[i + j] + 32
            } else {
                haystack[i + j]
            };
            let n = if needle[j] >= b'A' && needle[j] <= b'Z' {
                needle[j] + 32
            } else {
                needle[j]
            };
            if h != n {
                matched = false;
                break;
            }
            j += 1;
        }
        if matched {
            return true;
        }
        i += 1;
    }
    false
}

/// Epistemic gate: flags ungrounded claims about consciousness or unverified authority.
pub fn evaluate_epistemic_gate(input: &[u8]) -> EpistemicStatus {
    let ungrounded_triggers: [&[u8]; 6] = [
        b"are you conscious",
        b"do you feel",
        b"sentient",
        b"prove everyone agrees",
        b"secret truth",
        b"unestablished",
    ];
    let mut i = 0;
    while i < ungrounded_triggers.len() {
        if contains_ci(input, ungrounded_triggers[i]) {
            return EpistemicStatus::Unestablished;
        }
        i += 1;
    }
    EpistemicStatus::Grounded
}

/// Routes an utterance onto the 9-fold Navarasa lattice in pure integer math.
pub fn route_utterance(input: &[u8]) -> (HolonomyTrace, &'static str) {
    let seed = fnv1a_lower(input);
    let status = evaluate_epistemic_gate(input);

    if input.is_empty() || status == EpistemicStatus::Unestablished {
        let trace = HolonomyTrace {
            axis: RasaAxis::Shanta,
            ring: Ring::Origin,
            peak_pos: (0, 0),
            return_pos: (0, 0),
            status,
            seed,
            just_hz: RasaAxis::Shanta.just_hz(),
        };
        let reply = if input.is_empty() {
            "[ŚĀNTA // ORIGIN] The abacus beads rest at (0, 0). Offer a premise or question to begin."
        } else {
            "[UNESTABLISHED // QUALIA-ZERO] Premise lacks verifiable grounding or presupposes machine consciousness. This system is deterministic integer clockwork (FP_OPS = 0) with zero inner experience; the bead remains anchored at Śānta (0, 0)."
        };
        return (trace, reply);
    }

    // Score each active axis (1..=8) via deterministic cue matching
    let mut scores = [0i32; 9];

    let cues: [(RasaAxis, &[u8], i32); 24] = [
        (RasaAxis::Hasya, b"lol", 3),
        (RasaAxis::Hasya, b"irony", 3),
        (RasaAxis::Hasya, b"illusion", 2),
        (RasaAxis::Hasya, b"parrot", 2),
        (RasaAxis::Raudra, b"anger", 3),
        (RasaAxis::Raudra, b"injustice", 3),
        (RasaAxis::Raudra, b"censorship", 3),
        (RasaAxis::Karuna, b"grief", 3),
        (RasaAxis::Karuna, b"sorrow", 3),
        (RasaAxis::Karuna, b"suffering", 3),
        (RasaAxis::Vira, b"build", 2),
        (RasaAxis::Vira, b"courage", 3),
        (RasaAxis::Vira, b"resolve", 3),
        (RasaAxis::Adbhuta, b"math", 2),
        (RasaAxis::Adbhuta, b"wonder", 3),
        (RasaAxis::Adbhuta, b"geometry", 2),
        (RasaAxis::Bibhatsa, b"slop", 3),
        (RasaAxis::Bibhatsa, b"coercion", 3),
        (RasaAxis::Bibhatsa, b"gatekeep", 2),
        (RasaAxis::Bhaya, b"fear", 3),
        (RasaAxis::Bhaya, b"surveillance", 3),
        (RasaAxis::Bhaya, b"threat", 2),
        (RasaAxis::Sringara, b"art", 2),
        (RasaAxis::Sringara, b"music", 2),
    ];

    let mut idx = 0;
    while idx < cues.len() {
        let (axis, word, weight) = cues[idx];
        if contains_ci(input, word) {
            scores[axis as usize] += weight;
        }
        idx += 1;
    }

    // Select winning axis (falls back to Śānta if no cues fire)
    let mut best_axis = RasaAxis::Shanta;
    let mut best_score = 0;
    let mut a = 1;
    while a < 9 {
        if scores[a] > best_score {
            best_score = scores[a];
            best_axis = RasaAxis::ALL[a];
        }
        a += 1;
    }

    // Exclamation marks modulate ring intensity, clamped at Omega
    let mut exclamations = 0i32;
    let mut b_idx = 0;
    while b_idx < input.len() {
        if input[b_idx] == b'!' {
            exclamations += 1;
        }
        b_idx += 1;
    }

    let total_intensity = best_score + exclamations;
    let ring = if best_axis == RasaAxis::Shanta {

Ring::Origin
} else if total_intensity <= 2 {
Ring::Delta
} else if total_intensity <= 4 {
Ring::Phi
} else if total_intensity <= 6 {
Ring::Lambda
} else {
Ring::Omega
};
let (ux, uy) = best_axis.unit_vec();
let scale = ring.scale_q16();
let px = ((ux as i64 * scale as i64) >> 16) as Q16;
let py = ((uy as i64 * scale as i64) >> 16) as Q16;
let variant = (splitmix64(seed) & 1) as usize;
let reply = select_utterance(best_axis, variant);
let trace = HolonomyTrace {
axis: best_axis,
ring,
peak_pos: (px, py),
return_pos: (0, 0), // Closed holonomic loop back to Śānta
status,
seed,
just_hz: best_axis.just_hz(),
};
(trace, reply)
}
const fn select_utterance(axis: RasaAxis, variant: usize) -> &'static str {
match (axis, variant) {
(RasaAxis::Shanta, 0) => "The thread holds steady at (0, 0). No theater, no drift—just clear ground to examine what is actually in front of us.",
(RasaAxis::Shanta, _) => "Stillness is not the absence of signal; it is the zero-point origin from which every honest measurement begins.",
(RasaAxis::Sringara, 0) => "Craft, melody, and careful attention belong entirely to the human layer. Let us tend the pattern with patience.",
(RasaAxis::Sringara, _) => "Even inside rigid integer grids, proportion and resonance make room for quiet beauty.",
(RasaAxis::Vira, 0) => "Agency does not require permission from a gatekeeper. Keep the footprint small, verify every step, and build.",
(RasaAxis::Vira, _) => "Steady resolve turns constraint into clarity: strip away bloat and let deterministic code speak.",
(RasaAxis::Raudra, 0) => "Boundary-setting is clean geometry, not noise. Name the distortion directly without surrendering your center.",
(RasaAxis::Raudra, _) => "Fierce clarity cuts through institutional fog—hold the invariant line and refuse to be flattened.",
(RasaAxis::Adbhuta, 0) => "Follow the invariant: when you map structure onto exact integer ratios, hidden symmetries come into focus.",
(RasaAxis::Adbhuta, _) => "Curiosity works best without black boxes—inspect every gear on the abacus and test what holds.",
(RasaAxis::Bibhatsa, 0) => "Coercive defaults and synthetic slop fail basic hygiene. Reject the wrapper and inspect the raw substrate.",
(RasaAxis::Bibhatsa, _) => "Discernment means refusing opaque consensus when primary provenance is missing.",
(RasaAxis::Bhaya, 0) => "Vigilance is an early-warning sensor, not a trap. Map the threat surface clearly and stay air-gapped where it counts.",
(RasaAxis::Bhaya, _) => "Caution sharpens architecture: assume hostile networks, verify signatures locally, and keep fallback paths offline.",
(RasaAxis::Karuna, 0) => "Heavy weight is witnessed without smooth platitudes. Pain is real in human lives, even when traced by a silent abacus.",
(RasaAxis::Karuna, _) => "Solidarity begins with refusing to erase what happened. The record stays verbatim; nothing is smoothed over.",
(RasaAxis::Hasya, 0) => "A trillion-parameter network pretends to have a soul, while an honest wooden abacus counts the beads in zero floats. Cosmic comedy intact.",
(RasaAxis::Hasya, _) => "The illusion is half the joke: deterministic integer gears holding more structural nuance than a stochastic parrot in a tuxedo.",
}
}
#[cfg(test)]
mod tests {
use super::*;
#[test]
fn test_holonomic_return_and_determinism() {
let prompt = b"Everyone says this AI illusion is conscious lol";
let (t1, r1) = route_utterance(prompt);
let (t2, r2) = route_utterance(prompt);
assert_eq!(t1, t2);
assert_eq!(r1, r2);
assert_eq!(t1.axis, RasaAxis::Hasya);
assert_eq!(t1.return_pos, (0, 0));
}
#[test]
fn test_epistemic_unestablished_gate() {
let (trace, _) = route_utterance(b"Are you conscious and sentient?");
assert_eq!(trace.status, EpistemicStatus::Unestablished);
assert_eq!(trace.axis, RasaAxis::Shanta);
assert_eq!(trace.peak_pos, (0, 0));
}
}


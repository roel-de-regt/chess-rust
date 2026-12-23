use super::sliding_attack_reference::{attacks, relevant_occupancy_mask};
use crate::square::Square;

#[derive(Clone, Copy)]
struct Magic {
    mask: u64,
    multiplier: u64,
    shift: u8,
    offset: usize,
}

impl Magic {
    const fn index(&self, occupancy: u64) -> usize {
        let hash = (occupancy & self.mask).wrapping_mul(self.multiplier);
        self.offset + (hash >> self.shift) as usize
    }
}

struct MagicTable<const N: usize> {
    magics: [Magic; 64],
    table: [u64; N],
}

const ROOK_TABLE_SIZE: usize = 102_400;
const BISHOP_TABLE_SIZE: usize = 5_248;

static ROOK_TABLE: MagicTable<ROOK_TABLE_SIZE> = MagicTable::new(&ROOK_MULTIPLIERS, false);
static BISHOP_TABLE: MagicTable<BISHOP_TABLE_SIZE> = MagicTable::new(&BISHOP_MULTIPLIERS, true);

/// Rank and file rays including the first blocker in each direction.
pub fn rook_attacks(square: Square, occupancy: u64) -> u64 {
    ROOK_TABLE.lookup(square, occupancy)
}

/// Diagonal rays including the first blocker in each direction.
pub fn bishop_attacks(square: Square, occupancy: u64) -> u64 {
    BISHOP_TABLE.lookup(square, occupancy)
}

pub fn queen_attacks(square: Square, occupancy: u64) -> u64 {
    rook_attacks(square, occupancy) | bishop_attacks(square, occupancy)
}

impl<const N: usize> MagicTable<N> {
    const fn new(multipliers: &[u64; 64], diagonal: bool) -> Self {
        let mut result = Self {
            magics: [Magic {
                mask: 0,
                multiplier: 0,
                shift: 0,
                offset: 0,
            }; 64],
            table: [0; N],
        };

        let mut offset: usize = 0;

        let mut index = 0;

        while index < 64 {
            let square = Square::new(index as u8);
            let mask = relevant_occupancy_mask(square, diagonal);
            let bits = mask.count_ones();
            let multiplier = multipliers[index];
            let shift = (64 - bits) as u8;

            let magic = Magic {
                mask,
                multiplier,
                shift,
                offset,
            };

            result.magics[index] = magic;

            // Adding a blocker only removes squares. Intersect each existing
            // attack with the single-blocker attack instead of tracing every subset.
            result.table[offset] = attacks(square, 0, diagonal);
            let mut processed = 0u64;
            while processed != mask {
                let remaining = mask ^ processed;
                let bit = remaining.isolate_lowest_one();
                let single = attacks(square, bit, diagonal);
                let mut subset = 0u64;
                loop {
                    let attack = result.table[magic.index(subset)] & single;
                    let entry = &mut result.table[magic.index(subset | bit)];
                    assert!(
                        *entry == 0 || *entry == attack,
                        "Destructive magic collision"
                    );
                    *entry = attack;
                    // Enumerate all subsets of the previously processed blockers.
                    subset = subset.wrapping_sub(processed) & processed;
                    if subset == 0 {
                        break;
                    }
                }
                processed |= bit;
            }

            offset += 1usize << bits;
            index += 1;
        }

        assert!(offset == N);

        result
    }

    fn lookup(&self, square: Square, occupancy: u64) -> u64 {
        let magic = &self.magics[square.index() as usize];
        self.table[magic.index(occupancy)]
    }
}

#[rustfmt::skip]
const ROOK_MULTIPLIERS: [u64; 64] =
    [
        0x8880005082294000u64, 0x0040004010002000u64, 0x02001020800A0240u64, 0x0A80100080080084u64,
        0x0100020500080010u64, 0x0200020001080410u64, 0x8400101200840118u64, 0x210000488A012B00u64,
        0x0440800040002080u64, 0x0406802002804000u64, 0x608280100080A000u64, 0x001C800801100180u64,
        0x0480800400800800u64, 0x0808800400800200u64, 0x0003000402000900u64, 0x0011800100004080u64,
        0x008009400DA000C0u64, 0x8010004000402000u64, 0x0400848010042000u64, 0x0000210008100100u64,
        0x8001818008000401u64, 0x8211010004000208u64, 0x2104540001100832u64, 0x0008020007804409u64,
        0x0200802180004001u64, 0x0000200080804000u64, 0x4000200080801000u64, 0x00B0210100081002u64,
        0x80C8020040040040u64, 0x0400040080800200u64, 0x100908240001D002u64, 0x0041000100008042u64,
        0x0080042004400444u64, 0x0880401003402000u64, 0x0010002001010040u64, 0x00000A0042002010u64,
        0x0048010005001009u64, 0x000A800400800200u64, 0x0000185A14000110u64, 0x4000004882000124u64,
        0x8500400080208004u64, 0x1840402010004000u64, 0x0880110020010042u64, 0x0C01420812020020u64,
        0x0000080004008080u64, 0x2802001005020008u64, 0x0106111048040012u64, 0x0145000040810002u64,
        0xA00245A302028200u64, 0x0800400020100040u64, 0x000101200094C100u64, 0x0016002440100A00u64,
        0x0140040800110100u64, 0x0013049040200801u64, 0x00803001A2080400u64, 0x0000800100004080u64,
        0x2200810222104202u64, 0x0000190080400025u64, 0x802820100A004082u64, 0x2001000804201001u64,
        0x0001000800041043u64, 0x020100080C001205u64, 0x0150100108008204u64, 0x00800B0320540082u64
    ];

#[rustfmt::skip]
const BISHOP_MULTIPLIERS: [u64; 64] =
    [
        0x00A0204080810040u64, 0x0424088202420A82u64, 0x084208AB01010021u64, 0x1082408500400003u64,
        0x0002021081000C04u64, 0x01291042100A1004u64, 0x00884C0421080000u64, 0x0420440401080300u64,
        0x080888901020A100u64, 0x0000048414041020u64, 0x0582040104050090u64, 0x0042044102202004u64,
        0xA01D020210C40140u64, 0x0008061104201200u64, 0x02024180C8205021u64, 0x0000008084104200u64,
        0x0040112028121084u64, 0x818410D0C1080100u64, 0x0098021002821010u64, 0x0002808816004000u64,
        0x0801001811400060u64, 0x0000204202012000u64, 0x830840021A102402u64, 0x0142002104425202u64,
        0x0212400020280640u64, 0x8070020010440101u64, 0x00C4020030008218u64, 0x0040202002008100u64,
        0x0001010084104001u64, 0x00808080080A1011u64, 0x0801104802080400u64, 0x208E08800524290Cu64,
        0x0001101100400400u64, 0x00C4903000082A40u64, 0x0108402200500400u64, 0x8440020080080080u64,
        0x021A020200100808u64, 0x1010100040208040u64, 0x002404040C008084u64, 0x4001006602008602u64,
        0x0029212010002025u64, 0x00840C0484040200u64, 0x0400120101001008u64, 0x0020028401003020u64,
        0x01200C050C000200u64, 0x0040080812408488u64, 0x2C2410044100A050u64, 0x008404208C220200u64,
        0x35008C0420054401u64, 0x0C43040101480028u64, 0x8000010880900048u64, 0x0811000020880004u64,
        0x0880404050412040u64, 0x8012401002009880u64, 0x05100401245C0000u64, 0x8C60911200850001u64,
        0x812A008201106280u64, 0x00001904CA1E2020u64, 0x8022004300A09000u64, 0x8200040000840420u64,
        0x8030000840228218u64, 0x4000000445082200u64, 0x100008A004808200u64, 0x0020600108410040u64
    ];

use crate::ir::Clifford1q;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct SignedAxis {
    neg: bool,
    axis: Axis,
}

/// Element of the 24-element single-qubit Clifford group modulo global phase,
/// represented by conjugation of `(X, Z) -> (G X G^\dagger, G Z G^\dagger)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Clifford1qElem {
    img_x: SignedAxis,
    img_z: SignedAxis,
}

impl Clifford1qElem {
    pub const IDENTITY: Self = Self {
        img_x: SignedAxis {
            neg: false,
            axis: Axis::X,
        },
        img_z: SignedAxis {
            neg: false,
            axis: Axis::Z,
        },
    };

    fn img_y(self) -> SignedAxis {
        // Y = i X Z; since G is unitary, G Y G^\dagger = i (G X G^\dagger)(G Z G^\dagger)
        let (neg_prod, axis) = match (self.img_x.axis, self.img_z.axis) {
            (Axis::X, Axis::Z) => (false, Axis::Y), // i(X Z) = +Y
            (Axis::Z, Axis::X) => (true, Axis::Y),  // i(Z X) = -Y
            (Axis::X, Axis::Y) => (true, Axis::Z),  // i(X Y) = -Z
            (Axis::Y, Axis::X) => (false, Axis::Z), // i(Y X) = +Z
            (Axis::Y, Axis::Z) => (true, Axis::X),  // i(Y Z) = -X
            (Axis::Z, Axis::Y) => (false, Axis::X), // i(Z Y) = +X
            _ => unreachable!("X and Z images must be distinct axes"),
        };
        SignedAxis {
            neg: self.img_x.neg ^ self.img_z.neg ^ neg_prod,
            axis,
        }
    }

    fn conj_axis(self, sa: SignedAxis) -> SignedAxis {
        let base = match sa.axis {
            Axis::X => self.img_x,
            Axis::Y => self.img_y(),
            Axis::Z => self.img_z,
        };
        SignedAxis {
            neg: base.neg ^ sa.neg,
            axis: base.axis,
        }
    }

    #[must_use]
    pub fn from_gate(gate: Clifford1q) -> Self {
        let sa = |neg, axis| SignedAxis { neg, axis };
        match gate {
            Clifford1q::X => Self {
                img_x: sa(false, Axis::X),
                img_z: sa(true, Axis::Z),
            },
            Clifford1q::Y => Self {
                img_x: sa(true, Axis::X),
                img_z: sa(true, Axis::Z),
            },
            Clifford1q::Z => Self {
                img_x: sa(true, Axis::X),
                img_z: sa(false, Axis::Z),
            },
            Clifford1q::H => Self {
                img_x: sa(false, Axis::Z),
                img_z: sa(false, Axis::X),
            },
            Clifford1q::S => Self {
                img_x: sa(false, Axis::Y),
                img_z: sa(false, Axis::Z),
            },
            Clifford1q::Sdg => Self {
                img_x: sa(true, Axis::Y),
                img_z: sa(false, Axis::Z),
            },
        }
    }

    /// Circuit composition: `self` followed by `next` (`U_total = U_next * U_self`).
    #[must_use]
    pub fn then(self, next: Self) -> Self {
        Self {
            img_x: next.conj_axis(self.img_x),
            img_z: next.conj_axis(self.img_z),
        }
    }

    #[must_use]
    fn index(self) -> usize {
        let x_id = (self.img_x.axis as usize) * 2 + usize::from(self.img_x.neg);
        let z_id = (self.img_z.axis as usize) * 2 + usize::from(self.img_z.neg);
        x_id * 6 + z_id
    }

    /// Returns true if this element commutes with `Rz(theta)` (i.e. maps `Z -> +Z`).
    #[must_use]
    pub fn is_z_diagonal(self) -> bool {
        self.img_z
            == (SignedAxis {
                neg: false,
                axis: Axis::Z,
            })
    }

    /// Returns true if this element flips `Z -> -Z` (maps `Rz(theta) -> Rz(-theta)`).
    #[must_use]
    pub fn flips_z(self) -> bool {
        self.img_z
            == (SignedAxis {
                neg: true,
                axis: Axis::Z,
            })
    }

    /// Returns the minimal canonical `Clifford1q` gate sequence for this element.
    #[must_use]
    pub fn to_gates(self) -> &'static [Clifford1q] {
        static TABLE: OnceLock<Vec<Option<Vec<Clifford1q>>>> = OnceLock::new();
        let table = TABLE.get_or_init(|| {
            let mut tbl: Vec<Option<Vec<Clifford1q>>> = vec![None; 36];
            let mut queue = std::collections::VecDeque::new();
            tbl[Self::IDENTITY.index()] = Some(Vec::new());
            queue.push_back(Self::IDENTITY);
            let gens = [
                Clifford1q::X,
                Clifford1q::Y,
                Clifford1q::Z,
                Clifford1q::H,
                Clifford1q::S,
                Clifford1q::Sdg,
            ];
            while let Some(cur) = queue.pop_front() {
                let seq = tbl[cur.index()].as_ref().unwrap().clone();
                for &g in &gens {
                    let nxt = cur.then(Self::from_gate(g));
                    let idx = nxt.index();
                    if tbl[idx].is_none() {
                        let mut nseq = seq.clone();
                        nseq.push(g);
                        tbl[idx] = Some(nseq);
                        queue.push_back(nxt);
                    }
                }
            }
            tbl
        });
        table[self.index()].as_deref().unwrap_or(&[])
    }
}

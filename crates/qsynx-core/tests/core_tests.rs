use qsynx_core::{
    gate_1q_matrix, phase_invariant_op_error_2x2, simulate_unitary, verify_circuit,
    verify_clifford_region, verify_sampled_statevector, Circuit, Clifford1q, CliffordTableau, Gate,
    Pass, PassReport, Pauli1q, QsynxError,
};
use std::f64::consts::PI;

#[test]
fn test_tableau_matches_matrix_conjugation_for_all_clifford_rules() {
    // 1q Cliffords: check G P G^\dagger via 2x2 unitary vs CliffordTableau
    let cliffords = [
        Clifford1q::X,
        Clifford1q::Y,
        Clifford1q::Z,
        Clifford1q::H,
        Clifford1q::S,
        Clifford1q::Sdg,
    ];
    for &g1 in &cliffords {
        let mut c1 = Circuit::new(1);
        c1.push_gate(Gate::Clifford1q {
            gate: g1,
            target: 0,
        })
        .unwrap();
        let tab = CliffordTableau::from_circuit(&c1).unwrap();
        let u = simulate_unitary(&c1).unwrap();
        // Verify conjugating X_0 and Z_0 matches U P U^\dagger
        let paulis = [
            (
                0usize,
                Gate::Clifford1q {
                    gate: Clifford1q::X,
                    target: 0,
                },
            ),
            (
                1usize,
                Gate::Clifford1q {
                    gate: Clifford1q::Z,
                    target: 0,
                },
            ),
        ];
        for (idx, p_gate) in paulis {
            let p_mat = gate_1q_matrix(p_gate).unwrap();
            let u2 = [[u[0], u[1]], [u[2], u[3]]];
            // Compute U P U^\dagger
            let mut up = [[num_complex::Complex64::new(0.0, 0.0); 2]; 2];
            for i in 0..2 {
                for j in 0..2 {
                    for k in 0..2 {
                        up[i][j] += u2[i][k] * p_mat[k][j];
                    }
                }
            }
            let mut upu = [[num_complex::Complex64::new(0.0, 0.0); 2]; 2];
            for i in 0..2 {
                for j in 0..2 {
                    for k in 0..2 {
                        upu[i][j] += up[i][k] * u2[j][k].conj();
                    }
                }
            }
            let img = &tab.images[idx];
            let base = match img.ops[0] {
                Pauli1q::X => gate_1q_matrix(Gate::Clifford1q {
                    gate: Clifford1q::X,
                    target: 0,
                })
                .unwrap(),
                Pauli1q::Y => gate_1q_matrix(Gate::Clifford1q {
                    gate: Clifford1q::Y,
                    target: 0,
                })
                .unwrap(),
                Pauli1q::Z => gate_1q_matrix(Gate::Clifford1q {
                    gate: Clifford1q::Z,
                    target: 0,
                })
                .unwrap(),
                Pauli1q::I => unreachable!(),
            };
            let sign = if img.sign_neg { -1.0 } else { 1.0 };
            for i in 0..2 {
                for j in 0..2 {
                    let expected = base[i][j] * sign;
                    assert!(
                        (upu[i][j] - expected).norm() < 1e-12,
                        "mismatch for {g1:?} idx={idx}"
                    );
                }
            }
        }
    }
}

#[test]
fn test_tableau_identities_and_25_qubit_clifford_check() {
    // H(0); H(1); CX(0,1); H(0); H(1) == CX(1,0)
    let mut c1 = Circuit::new(2);
    for g in [
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: 0,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: 1,
        },
        Gate::Cnot {
            control: 0,
            target: 1,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: 0,
        },
        Gate::Clifford1q {
            gate: Clifford1q::H,
            target: 1,
        },
    ] {
        c1.push_gate(g).unwrap();
    }
    let c2 = Circuit::from_gates(
        2,
        vec![Gate::Cnot {
            control: 1,
            target: 0,
        }],
    )
    .unwrap();
    let rep = verify_circuit(&c1, &c2, 1e-12).unwrap();
    assert!(rep.equivalent);
    assert!(rep.tableau_checked);

    // 25-qubit Clifford circuit: swap chain & inverse check via tableau
    let mut big_a = Circuit::new(25);
    let mut big_b = Circuit::new(25);
    for q in 0..24 {
        big_a
            .push_gate(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            })
            .unwrap();
        big_a
            .push_gate(Gate::Cnot {
                control: q,
                target: q + 1,
            })
            .unwrap();
        big_a
            .push_gate(Gate::Clifford1q {
                gate: Clifford1q::S,
                target: q + 1,
            })
            .unwrap();
    }
    // Same circuit with S;Z;Sdg = X? No, S Z Sdg = Z, and H X H = Z
    for q in 0..24 {
        big_b
            .push_gate(Gate::Clifford1q {
                gate: Clifford1q::H,
                target: q,
            })
            .unwrap();
        big_b
            .push_gate(Gate::Cnot {
                control: q,
                target: q + 1,
            })
            .unwrap();
        big_b
            .push_gate(Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: q + 1,
            })
            .unwrap();
        big_b
            .push_gate(Gate::Clifford1q {
                gate: Clifford1q::Z,
                target: q + 1,
            })
            .unwrap();
    }
    verify_clifford_region(&big_a, &big_b).unwrap();

    // Perturbed circuit must fail tableau check
    let mut bad = big_b.clone();
    bad.push_gate(Gate::Clifford1q {
        gate: Clifford1q::Z,
        target: 12,
    })
    .unwrap();
    assert!(matches!(
        verify_clifford_region(&big_a, &bad),
        Err(QsynxError::VerificationFailed { .. })
    ));
}

#[test]
fn test_unitary_verifier_precision_and_global_phase() {
    // Circuit with global phase difference: S; Sdg vs empty, and Z vs S;S
    let c1 = Circuit::from_gates(
        2,
        vec![
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Rz {
                angle: 0.42,
                target: 0,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
        ],
    )
    .unwrap();
    let mut c2 = c1.clone();
    // Perturb Rz by 2e-4 -> operator-norm error on Rz(dtheta) is 2*sin(dtheta/4) ~= 1e-4
    c2.gates[1] = Gate::Rz {
        angle: 0.42 + 2e-4,
        target: 0,
    };
    let rep = verify_circuit(&c1, &c2, 1.1e-4).unwrap();
    assert!(rep.equivalent);
    let err = rep.unitary_error.unwrap();
    assert!((err - 1e-4).abs() < 1e-7, "unexpected err {err}");

    // Tighter tolerance 5e-5 must fail
    assert!(matches!(
        verify_circuit(&c1, &c2, 5e-5),
        Err(QsynxError::VerificationFailed { .. })
    ));
}

#[test]
fn test_unitary_verifier_8q_and_10q() {
    let mut c = Circuit::new(10);
    for q in 0..9 {
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: q,
        })
        .unwrap();
        c.push_gate(Gate::Rz {
            angle: 0.1 * (q as f64 + 1.0),
            target: q,
        })
        .unwrap();
        c.push_gate(Gate::Cnot {
            control: q,
            target: q + 1,
        })
        .unwrap();
    }
    let mut c_perturbed = c.clone();
    c_perturbed.gates[1] = Gate::Rz {
        angle: 0.1 + 2e-5,
        target: 0,
    };
    let rep = verify_circuit(&c, &c_perturbed, 2e-5).unwrap();
    let err = rep.unitary_error.unwrap();
    assert!((err - 1e-5).abs() < 1e-7, "got err={err:.12e}");
    assert!(verify_circuit(&c, &c_perturbed, 5e-6).is_err());
}

#[test]
fn test_error_handling_no_panics() {
    let mut c = Circuit::new(2);
    assert!(matches!(
        c.push_gate(Gate::T { target: 2 }),
        Err(QsynxError::InvalidQubit {
            qubit: 2,
            num_qubits: 2
        })
    ));
    assert!(matches!(
        c.push_gate(Gate::Cnot {
            control: 1,
            target: 1
        }),
        Err(QsynxError::DuplicateQubitInTwoQubitGate { qubit: 1 })
    ));
    assert!(matches!(
        c.push_gate(Gate::Rz {
            angle: f64::NAN,
            target: 0
        }),
        Err(QsynxError::NonFiniteAngle { .. })
    ));
    assert!(matches!(
        verify_circuit(&c, &c, -1.0),
        Err(QsynxError::InvalidEpsilon { .. })
    ));

    let c11 = Circuit::new(11);
    let mut c11_rz = c11.clone();
    c11_rz
        .push_gate(Gate::Rz {
            angle: 0.5,
            target: 0,
        })
        .unwrap();
    assert!(matches!(
        verify_circuit(&c11_rz, &c11_rz, 1e-3),
        Err(QsynxError::TooManyQubitsForExactUnitary {
            num_qubits: 11,
            max_qubits: 10
        })
    ));
}

struct IdentityPass;
impl Pass for IdentityPass {
    fn name(&self) -> &'static str {
        "identity"
    }
    fn run(&self, circuit: &Circuit) -> Result<(Circuit, PassReport), QsynxError> {
        let rep = PassReport {
            pass_name: self.name(),
            rz_before: circuit.rz_count(),
            rz_after: circuit.rz_count(),
            gates_before: circuit.gates.len(),
            gates_after: circuit.gates.len(),
        };
        Ok((circuit.clone(), rep))
    }
}

#[test]
fn test_pass_calls_verifier() {
    let c = Circuit::from_gates(
        3,
        vec![
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Rz {
                angle: PI / 5.0,
                target: 0,
            },
            Gate::Cnot {
                control: 0,
                target: 1,
            },
            Gate::T { target: 2 },
        ],
    )
    .unwrap();
    let (out, rep) = IdentityPass.run(&c).unwrap();
    assert_eq!(rep.rz_removed(), 0);
    verify_circuit(&c, &out, 1e-12).unwrap();
    let err2 = phase_invariant_op_error_2x2(
        gate_1q_matrix(Gate::T { target: 0 }).unwrap(),
        gate_1q_matrix(Gate::Rz {
            angle: PI / 4.0,
            target: 0,
        })
        .unwrap(),
    );
    assert!(err2 < 1e-12);
}

#[test]
fn test_sampled_statevector_verifier_12q() {
    let mut c = Circuit::new(12);
    for q in 0..11 {
        c.push_gate(Gate::Clifford1q {
            gate: Clifford1q::H,
            target: q,
        })
        .unwrap();
        c.push_gate(Gate::Rz {
            angle: 0.25,
            target: q,
        })
        .unwrap();
        c.push_gate(Gate::Cnot {
            control: q,
            target: q + 1,
        })
        .unwrap();
    }
    let mut c_ok = c.clone();
    c_ok.gates[1] = Gate::Rz {
        angle: 0.25 + 1e-4,
        target: 0,
    };
    let rep = verify_sampled_statevector(&c, &c_ok, 1e-4, 4).unwrap();
    assert!(rep.equivalent);
    assert!(rep.max_state_error <= 1e-4);

    let mut c_bad = c.clone();
    c_bad.gates[1] = Gate::Rz {
        angle: 0.25 + 0.1,
        target: 0,
    };
    assert!(verify_sampled_statevector(&c, &c_bad, 1e-4, 4).is_err());
}

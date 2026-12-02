use qsynx_core::{optimize_pre_synthesis, verify_circuit, Circuit, Clifford1q, Gate};
use qsynx_io::parse_qasm;
use qsynx_synth::{
    compile_circuit, compress_1q_blocks, conjugate_sequence, exact_pi4_rz, synthesize_circuit_with,
    try_exact_small_t_1q, zyz_euler_decompose, MemoizedSynthesizer, RotSynthesizer,
    RsGridsynthSynthesizer, SynthConfig,
};
use std::f64::consts::PI;
use std::path::Path;

#[test]
fn test_exact_pi4_recognition() {
    for k in -16..=16 {
        let theta = (k as f64) * PI / 4.0;
        let gates = exact_pi4_rz(theta, 1e-12).expect("multiple of pi/4");
        let expected = Circuit::from_gates(
            1,
            vec![Gate::Rz {
                angle: theta,
                target: 0,
            }],
        )
        .unwrap();
        let mut actual = Circuit::new(1);
        for g in gates {
            actual.push_gate(g.into_gate(0)).unwrap();
        }
        verify_circuit(&expected, &actual, 1e-12).unwrap();
    }
}

#[test]
fn test_conjugate_symmetry_for_negative_angles() {
    let synth = RsGridsynthSynthesizer;
    for theta in [0.19, 0.73, 1.41, 2.55] {
        let pos_seq = synth.synthesize_rz(theta, 1e-5).unwrap();
        let neg_seq = conjugate_sequence(&pos_seq);

        let expected = Circuit::from_gates(
            1,
            vec![Gate::Rz {
                angle: -theta,
                target: 0,
            }],
        )
        .unwrap();
        let mut actual = Circuit::new(1);
        for g in neg_seq {
            actual.push_gate(g.into_gate(0)).unwrap();
        }
        verify_circuit(&expected, &actual, 1e-5).unwrap();
    }
}

#[test]
fn test_memoized_synthesizer_hits_on_repeated_and_negated_angles() {
    let mem = MemoizedSynthesizer::new(RsGridsynthSynthesizer);
    let _ = mem.synthesize_rz(0.37, 1e-4).unwrap();
    let _ = mem.synthesize_rz(-0.37, 1e-4).unwrap();
    let _ = mem.synthesize_rz(0.37, 1e-4).unwrap();
    let (hits, misses) = mem.cache_stats();
    assert_eq!(misses, 1);
    assert_eq!(hits, 2);
}

#[test]
fn test_whole_unitary_small_t_and_zyz_compression() {
    // 1. Exact 2-T unitary built from H; T; S; H; Tdg; H -> should be found by try_exact_small_t_1q
    let c = Circuit::from_gates(
        1,
        vec![
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::T { target: 0 },
            Gate::Clifford1q {
                gate: Clifford1q::S,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Tdg { target: 0 },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
        ],
    )
    .unwrap();
    let u_vec = qsynx_core::simulate_unitary(&c).unwrap();
    let u2 = [[u_vec[0], u_vec[1]], [u_vec[2], u_vec[3]]];
    let exact = try_exact_small_t_1q(u2, 1e-10).expect("must find <=2 T sequence");
    let mut rebuilt = Circuit::new(1);
    for g in exact {
        rebuilt.push_gate(g.into_gate(0)).unwrap();
    }
    verify_circuit(&c, &rebuilt, 1e-10).unwrap();
    assert!(rebuilt.stats().t_count <= 2);

    // 2. Long 1q rotation chain (>3 Rz) collapses to <=3 Rz via ZYZ Euler compression
    let chain = Circuit::from_gates(
        1,
        vec![
            Gate::Rz {
                angle: 0.21,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Rz {
                angle: 0.43,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::S,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Rz {
                angle: -0.65,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::H,
                target: 0,
            },
            Gate::Rz {
                angle: 0.87,
                target: 0,
            },
            Gate::Clifford1q {
                gate: Clifford1q::Sdg,
                target: 0,
            },
            Gate::Rz {
                angle: 0.12,
                target: 0,
            },
        ],
    )
    .unwrap();
    let compressed = compress_1q_blocks(&chain).unwrap();
    verify_circuit(&chain, &compressed, 1e-10).unwrap();
    assert!(
        compressed.rz_count() <= 3,
        "got {} Rz",
        compressed.rz_count()
    );
    let _ = zyz_euler_decompose(u2);
}

#[test]
fn test_batch_synthesis_raw_vs_cached_and_verifier() {
    let bench_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("bench/circuits");

    let synth = RsGridsynthSynthesizer;
    println!(
        "\n{:<14} {:>6} {:>7} {:>7} {:>10} {:>10} {:>8}",
        "circuit", "rz", "uniq", "hits", "raw_ms", "cached_ms", "speedup"
    );

    for name in [
        "ising_3q",
        "ising_8q",
        "heisenberg_3q",
        "uccsd_4q",
        "qpe_10q",
        "qft_10q",
    ] {
        let src = std::fs::read_to_string(bench_dir.join(format!("{name}.qasm"))).unwrap();
        let c = parse_qasm(&src).unwrap();
        let (opt, _) = optimize_pre_synthesis(&c).unwrap();

        let (out_raw, st_raw) = synthesize_circuit_with(
            &opt,
            1e-3,
            &synth,
            SynthConfig {
                use_cache: false,
                parallel: false,
                compress_1q: true,
                post_cleanup: true,
            },
        )
        .unwrap();

        let (out_cached, st_cached) = synthesize_circuit_with(
            &opt,
            1e-3,
            &synth,
            SynthConfig {
                use_cache: true,
                parallel: true,
                compress_1q: true,
                post_cleanup: true,
            },
        )
        .unwrap();

        verify_circuit(&c, &out_raw, 1e-3).unwrap();
        verify_circuit(&c, &out_cached, 1e-3).unwrap();

        let raw_ms = st_raw.synth_wall_ns as f64 / 1e6;
        let cached_ms = st_cached.synth_wall_ns as f64 / 1e6;
        let speedup = raw_ms / cached_ms.max(0.001);
        println!(
            "{:<14} {:>6} {:>7} {:>7} {:>10.2} {:>10.2} {:>7.2}x",
            name,
            st_cached.total_rz,
            st_cached.unique_angles,
            st_cached.cache_hits,
            raw_ms,
            cached_ms,
            speedup
        );
    }
}

#[test]
fn test_full_compile_pipeline_t_depth_and_report() {
    let bench_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("bench/circuits");

    for name in [
        "ising_3q",
        "heisenberg_3q",
        "uccsd_4q",
        "qpe_10q",
        "qft_10q",
    ] {
        let src = std::fs::read_to_string(bench_dir.join(format!("{name}.qasm"))).unwrap();
        let c = parse_qasm(&src).unwrap();
        let (compiled, report) = compile_circuit(&c, 1e-3, SynthConfig::default()).unwrap();
        assert!(compiled.is_clifford_t());
        assert_eq!(compiled.num_qubits, c.num_qubits);
        assert_eq!(report.logical_qubits, c.num_qubits);
        assert!(report.t_depth <= report.t_depth_before_schedule);
        assert!(report.error_bound <= 1e-3);
        verify_circuit(&c, &compiled, 1e-3).unwrap();
        println!(
            "full pipeline {name}: T={}, Td={} (before_sched={}), C={}, err_bound={:.3e}",
            report.t_count,
            report.t_depth,
            report.t_depth_before_schedule,
            report.clifford_count,
            report.error_bound
        );
    }
}

use qsynx_core::{
    optimize_pre_synthesis, verify_circuit, CancelInversesPass, CommuteCliffordsPass,
    FusePhaseGadgetsPass, MergeSamePauliPass, Pass,
};
use qsynx_io::parse_qasm;
use std::path::Path;

#[test]
fn test_phase2_passes_on_all_benchmark_circuits() {
    let bench_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("bench/circuits");

    let names = [
        "ising_3q",
        "ising_8q",
        "heisenberg_3q",
        "heisenberg_8q",
        "uccsd_4q",
        "uccsd_8q",
        "vqe_su2_8q",
        "qaoa_8q",
        "qaoa_12q",
        "qpe_10q",
        "qpe_16q",
        "qpe_20q",
        "qft_10q",
        "qft_20q",
        "qft_30q",
    ];

    println!(
        "\n{:<14} {:>7} {:>9} {:>9} {:>9} {:>9} {:>9}",
        "circuit", "raw_rz", "cancel", "commute", "fuse", "merge", "final_rz"
    );
    for name in names {
        let src = std::fs::read_to_string(bench_dir.join(format!("{name}.qasm"))).unwrap();
        let c = parse_qasm(&src).unwrap();
        let raw_rz = c.rz_count();

        let (c1, _) = CancelInversesPass.run(&c).unwrap();
        let (c2, _) = CommuteCliffordsPass.run(&c1).unwrap();
        let (c3, _) = FusePhaseGadgetsPass.run(&c2).unwrap();
        let (c4, _) = MergeSamePauliPass.run(&c3).unwrap();
        let (cfinal, _reps) = optimize_pre_synthesis(&c).unwrap();

        if c.num_qubits <= 10 {
            verify_circuit(&c, &c1, 1e-10).unwrap();
            verify_circuit(&c, &c2, 1e-10).unwrap();
            verify_circuit(&c, &c3, 1e-10).unwrap();
            verify_circuit(&c, &c4, 1e-10).unwrap();
            verify_circuit(&c, &cfinal, 1e-10).unwrap();
        }

        println!(
            "{:<14} {:>7} {:>9} {:>9} {:>9} {:>9} {:>9}",
            name,
            raw_rz,
            c1.rz_count(),
            c2.rz_count(),
            c3.rz_count(),
            c4.rz_count(),
            cfinal.rz_count()
        );
    }
}

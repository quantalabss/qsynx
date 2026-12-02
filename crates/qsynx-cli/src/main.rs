use clap::{Parser, Subcommand};
use qsynx_core::{verify_circuit, verify_sampled_statevector, MAX_EXACT_UNITARY_QUBITS};
use qsynx_io::{emit_qasm3, parse_qasm};
use qsynx_synth::{compile_circuit, SynthConfig};
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(
    name = "qsynx",
    version,
    about = "SDK-agnostic fault-tolerant Clifford+T quantum circuit compiler"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect an OpenQASM 2.0/3.0 circuit and print resource metrics
    Inspect {
        /// Path to input OpenQASM file
        input: PathBuf,
    },
    /// Compile an OpenQASM 2.0/3.0 circuit into Clifford+T OpenQASM 3.0 and optional JSON report
    Compile {
        /// Path to input OpenQASM file
        input: PathBuf,
        /// Target total approximation error epsilon
        #[arg(long, default_value_t = 1e-3)]
        eps: f64,
        /// Optional output OpenQASM 3.0 path (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Optional path to write JSON resource report (prints to stderr if omitted with stdout output)
        #[arg(long)]
        report: Option<PathBuf>,
        /// Disable synthesis angle memoization cache (for benchmarking)
        #[arg(long)]
        no_cache: bool,
        /// Disable Rayon parallel synthesis (for benchmarking)
        #[arg(long)]
        no_parallel: bool,
    },
    /// Verify equivalence of two OpenQASM circuits up to global phase
    Verify {
        /// Reference OpenQASM file
        reference: PathBuf,
        /// Compiled OpenQASM file
        compiled: PathBuf,
        /// Target approximation error tolerance
        #[arg(long, default_value_t = 1e-3)]
        eps: f64,
        /// Number of random product-state samples for 11..=20 qubit circuits
        #[arg(long, default_value_t = 8)]
        samples: usize,
    },
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Inspect { input } => {
            let src = fs::read_to_string(&input)?;
            let circuit = parse_qasm(&src)?;
            println!("{}", serde_json::to_string_pretty(&circuit.stats())?);
        }
        Commands::Compile {
            input,
            eps,
            output,
            report,
            no_cache,
            no_parallel,
        } => {
            let src = fs::read_to_string(&input)?;
            let circuit = parse_qasm(&src)?;
            let cfg = SynthConfig {
                use_cache: !no_cache,
                parallel: !no_parallel,
                compress_1q: true,
                post_cleanup: true,
            };
            let (compiled, rep) = compile_circuit(&circuit, eps, cfg)?;
            let qasm_out = emit_qasm3(&compiled);
            if let Some(path) = output {
                fs::write(path, qasm_out)?;
            } else {
                print!("{qasm_out}");
            }
            let rep_json = serde_json::to_string_pretty(&rep)?;
            if let Some(rep_path) = report {
                fs::write(rep_path, rep_json)?;
            } else {
                eprintln!("{rep_json}");
            }
        }
        Commands::Verify {
            reference,
            compiled,
            eps,
            samples,
        } => {
            let ref_c = parse_qasm(&fs::read_to_string(&reference)?)?;
            let cmp_c = parse_qasm(&fs::read_to_string(&compiled)?)?;
            if ref_c.num_qubits <= MAX_EXACT_UNITARY_QUBITS
                || (ref_c.is_clifford_only() && cmp_c.is_clifford_only())
            {
                let rep = verify_circuit(&ref_c, &cmp_c, eps)?;
                println!(
                    "{}",
                    serde_json::json!({
                        "equivalent": rep.equivalent,
                        "unitary_error": rep.unitary_error,
                        "tableau_checked": rep.tableau_checked,
                        "mode": "exact",
                    })
                );
            } else {
                let rep = verify_sampled_statevector(&ref_c, &cmp_c, eps, samples)?;
                println!(
                    "{}",
                    serde_json::json!({
                        "equivalent": rep.equivalent,
                        "unitary_error": rep.max_state_error,
                        "mean_state_error": rep.mean_state_error,
                        "samples": rep.num_samples,
                        "mode": "sampled_statevector",
                    })
                );
            }
        }
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

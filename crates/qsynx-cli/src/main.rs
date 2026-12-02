use clap::{Parser, Subcommand};
use qsynx_core::{verify_circuit, Circuit, QsynxError};
use qsynx_io::{emit_qasm3, parse_qasm};
use qsynx_synth::{RotSynthesizer, RsGridsynthSynthesizer};
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "qsynx", version, about = "SDK-agnostic fault-tolerant Clifford+T circuit compiler")]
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
    /// Compile an OpenQASM 2.0/3.0 circuit into Clifford+T OpenQASM 3.0
    Compile {
        /// Path to input OpenQASM file
        input: PathBuf,
        /// Target total approximation error epsilon
        #[arg(long, default_value_t = 1e-3)]
        eps: f64,
        /// Optional output OpenQASM 3.0 path (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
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
    },
}

fn compile_basic(circuit: &Circuit, eps: f64) -> Result<Circuit, QsynxError> {
    if !eps.is_finite() || eps <= 0.0 {
        return Err(QsynxError::InvalidEpsilon { eps });
    }
    let n_rz = circuit.rz_count().max(1);
    let eps_gate = eps / (n_rz as f64);
    let synth = RsGridsynthSynthesizer;
    let mut out = Circuit::new(circuit.num_qubits);
    out.qreg_name = circuit.qreg_name.clone();
    for &gate in &circuit.gates {
        match gate {
            qsynx_core::Gate::Rz { angle, target } => {
                for g in synth.synthesize_rz(angle, eps_gate)? {
                    out.push_gate(g.into_gate(target))?;
                }
            }
            other => out.push_gate(other)?,
        }
    }
    Ok(out)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Inspect { input } => {
            let src = fs::read_to_string(&input)?;
            let circuit = parse_qasm(&src)?;
            println!("{}", serde_json::to_string_pretty(&circuit.stats())?);
        }
        Commands::Compile { input, eps, output } => {
            let src = fs::read_to_string(&input)?;
            let circuit = parse_qasm(&src)?;
            let compiled = compile_basic(&circuit, eps)?;
            let qasm_out = emit_qasm3(&compiled);
            if let Some(path) = output {
                fs::write(path, qasm_out)?;
            } else {
                print!("{qasm_out}");
            }
        }
        Commands::Verify {
            reference,
            compiled,
            eps,
        } => {
            let ref_c = parse_qasm(&fs::read_to_string(&reference)?)?;
            let cmp_c = parse_qasm(&fs::read_to_string(&compiled)?)?;
            let rep = verify_circuit(&ref_c, &cmp_c, eps)?;
            println!(
                "{}",
                serde_json::json!({
                    "equivalent": rep.equivalent,
                    "unitary_error": rep.unitary_error,
                    "tableau_checked": rep.tableau_checked,
                })
            );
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

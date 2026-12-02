use qsynx_io::parse_qasm;

/// Deterministic mutation/random-byte fuzzer smoke test ensuring `parse_qasm` never panics
/// on arbitrary malformed or adversarial UTF-8 inputs.
#[test]
fn test_parser_mutation_fuzz_no_panic() {
    let seeds = [
        "OPENQASM 2.0; include \"qelib1.inc\"; qreg q[2]; h q[0]; cx q[0], q[1];",
        "OPENQASM 3.0; include \"stdgates.inc\"; qubit[2] q; rz(pi/4) q[0];",
        "gate foo(a, b) x, y { rx(a) x; cx x, y; rz(b) y; } qreg q[2]; foo(1.2, -3.4) q[0], q[1];",
    ];

    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next_u64 = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    for iter in 0..5000usize {
        let seed = seeds[iter % seeds.len()].as_bytes().to_vec();
        let mut buf = seed;
        let ops = (next_u64() % 6) + 1;
        for _ in 0..ops {
            if buf.is_empty() {
                break;
            }
            let choice = next_u64() % 4;
            let pos = (next_u64() as usize) % buf.len();
            match choice {
                0 => {
                    buf[pos] = (next_u64() & 0x7f) as u8;
                }
                1 => {
                    buf.remove(pos);
                }
                2 => {
                    let ch = (next_u64() & 0x7f) as u8;
                    buf.insert(pos, ch);
                }
                _ => {
                    let end = ((pos + 8).min(buf.len())).max(pos);
                    buf.drain(pos..end);
                }
            }
        }
        let s = String::from_utf8_lossy(&buf);
        let _ = parse_qasm(&s);
    }

    // Also test pure pseudo-random ASCII strings
    for _ in 0..2000 {
        let len = (next_u64() % 120) as usize;
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            let b = (0x20 + (next_u64() % 95) as u8) as char;
            s.push(b);
        }
        let _ = parse_qasm(&s);
    }
}

use rsgridsynth::config::config_from_theta_epsilon;
use rsgridsynth::gridsynth::gridsynth_gates;
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead};
use std::time::Instant;

#[derive(Deserialize)]
struct Req {
    theta: f64,
    epsilon: f64,
}

#[derive(Serialize)]
struct Resp {
    gates: String,
    elapsed_ns: u128,
}

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) if !l.trim().is_empty() => l,
            _ => continue,
        };
        let req: Req = serde_json::from_str(&line).expect("valid json");
        let start = Instant::now();
        let mut cfg = config_from_theta_epsilon(req.theta, req.epsilon, 0, false, false);
        let res = gridsynth_gates(&mut cfg);
        let elapsed_ns = start.elapsed().as_nanos();
        let resp = Resp {
            gates: res.gates,
            elapsed_ns,
        };
        println!("{}", serde_json::to_string(&resp).unwrap());
    }
}

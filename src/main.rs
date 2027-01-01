
use agent_evolution_loop::*;
fn main() {
    let base = Score{tests_passed:34,tests_total:34,verified_claims:12,rejected_claims:0,bench_ms:10.0};
    let cand = Score{tests_passed:40,tests_total:40,verified_claims:15,rejected_claims:0,bench_ms:9.0};
    let mut evo = EvolutionLoop::new(base);
    println!("current gen{} score {:.2}", evo.current.id, base.value());
    println!("candidate verdict: {:?}", evo.evaluate(cand));
    println!("approve: {:?}", evo.approve(cand, true));
    println!("current gen{} score {:.2}", evo.current.id, evo.current.score.value());
    println!("deposit auto-allowed: {}", EvolutionLoop::auto_allowed("deposit"));
    println!("audit intact: {}", evo.audit_intact());
    println!("evolution loop ok");
}

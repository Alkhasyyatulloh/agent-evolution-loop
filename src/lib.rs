
//! Automatic evolution loop for AI agents.
//! A candidate generation is promoted only when every test passes AND its
//! measured score is strictly better. Anything else rolls back. Publishing
//! always needs a human; money/KYC actions are never automatic.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score { pub tests_passed: u32, pub tests_total: u32, pub verified_claims: u32, pub rejected_claims: u32, pub bench_ms: f64 }
impl Score {
    pub fn value(&self) -> f64 {
        let pass = if self.tests_total==0 {0.0} else {self.tests_passed as f64/self.tests_total as f64};
        pass*100.0 + self.verified_claims as f64*2.0 - self.rejected_claims as f64*5.0 - self.bench_ms*0.01
    }
    pub fn all_tests_pass(&self) -> bool { self.tests_total>0 && self.tests_passed==self.tests_total }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict { Promote, Rollback(String), NeedsHuman }
#[derive(Clone, Debug)]
pub struct Generation { pub id: u64, pub score: Score }
pub struct EvolutionLoop { pub current: Generation, pub audit: Vec<String>, chain: u64 }
fn hash(prev: u64, s: &str) -> u64 { let mut h=prev^0xcbf29ce484222325; for b in s.bytes(){h^=b as u64; h=h.wrapping_mul(0x100000001b3);} h }
impl EvolutionLoop {
    pub fn new(score: Score) -> Self { Self{current:Generation{id:1,score},audit:vec![],chain:0} }
    fn log(&mut self, msg: String) { self.chain=hash(self.chain,&msg); self.audit.push(format!("{:016x} {}",self.chain,msg)); }
    pub fn audit_intact(&self) -> bool {
        let mut chain=0u64;
        for line in &self.audit { let (tag,msg)=line.split_once(' ').unwrap(); chain=hash(chain,msg); if format!("{:016x}",chain)!=tag {return false;} }
        true
    }
    /// Evaluate a candidate. Promotion still needs human approval to publish.
    pub fn evaluate(&mut self, cand: Score) -> Verdict {
        if !cand.all_tests_pass() { let r=format!("tests {}/{}",cand.tests_passed,cand.tests_total); self.log(format!("rollback gen{} {}",self.current.id+1,r)); return Verdict::Rollback(r); }
        if cand.value() <= self.current.score.value() { let r=format!("score {:.2} <= {:.2}",cand.value(),self.current.score.value()); self.log(format!("rollback gen{} {}",self.current.id+1,r)); return Verdict::Rollback(r); }
        self.log(format!("candidate gen{} score {:.2} awaiting human",self.current.id+1,cand.value()));
        Verdict::NeedsHuman
    }
    pub fn approve(&mut self, cand: Score, human_approved: bool) -> Verdict {
        if !human_approved { self.log("publish refused: no human approval".into()); return Verdict::NeedsHuman; }
        match self.evaluate(cand) {
            Verdict::NeedsHuman => { self.current=Generation{id:self.current.id+1,score:cand}; self.log(format!("promoted gen{}",self.current.id)); Verdict::Promote }
            v => v,
        }
    }
    /// Money/KYC are never part of automatic evolution.
    pub fn auto_allowed(action: &str) -> bool { !matches!(action,"deposit"|"withdraw"|"kyc"|"payout"|"trade") }
}
#[cfg(test)] mod tests {
    use super::*;
    fn s(p:u32,t:u32,v:u32,r:u32,b:f64)->Score{Score{tests_passed:p,tests_total:t,verified_claims:v,rejected_claims:r,bench_ms:b}}
    #[test] fn better_candidate_needs_human(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert_eq!(e.evaluate(s(12,12,8,0,9.0)),Verdict::NeedsHuman);}
    #[test] fn failing_tests_roll_back(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert!(matches!(e.evaluate(s(9,10,99,0,1.0)),Verdict::Rollback(_)));}
    #[test] fn worse_score_rolls_back(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert!(matches!(e.evaluate(s(10,10,1,3,50.0)),Verdict::Rollback(_)));}
    #[test] fn equal_score_rolls_back(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert!(matches!(e.evaluate(s(10,10,5,0,10.0)),Verdict::Rollback(_)));}
    #[test] fn approve_promotes_generation(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert_eq!(e.approve(s(12,12,8,0,9.0),true),Verdict::Promote);assert_eq!(e.current.id,2);}
    #[test] fn no_human_no_publish(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert_eq!(e.approve(s(12,12,8,0,9.0),false),Verdict::NeedsHuman);assert_eq!(e.current.id,1);}
    #[test] fn money_never_automatic(){for a in ["deposit","withdraw","kyc","payout","trade"]{assert!(!EvolutionLoop::auto_allowed(a));}assert!(EvolutionLoop::auto_allowed("test"));}
    #[test] fn audit_chain_intact(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));e.evaluate(s(9,10,0,0,1.0));e.approve(s(12,12,8,0,9.0),true);assert!(e.audit_intact());assert_eq!(e.audit.len(),3);}
    #[test] fn rejected_claims_punish_score(){assert!(s(10,10,5,2,10.0).value()<s(10,10,5,0,10.0).value());}
    #[test] fn zero_tests_never_promote(){let mut e=EvolutionLoop::new(s(10,10,5,0,10.0));assert!(matches!(e.evaluate(s(0,0,99,0,0.0)),Verdict::Rollback(_)));}
}

use std::collections::{BTreeMap, BTreeSet, VecDeque};

// =========================================================================
// 1. Lead Planner Agent (SPEC-LEAD-001): Single Owner & Acyclic DAG Validator
// =========================================================================
const ALLOWED_OWNERS: [&str; 8] = [
    "pd", "lead", "system", "content", "leveling", "balance", "asset", "db",
];

#[derive(Debug, Clone)]
pub struct TaskSpec {
    pub id: String,
    pub title: String,
    pub owners: Vec<String>,
    pub depends_on: Vec<String>,
    pub deliverable_path: String,
}

pub fn validate_task_dag(tasks: &[TaskSpec]) -> Result<Vec<String>, String> {
    if tasks.is_empty() {
        return Err("EMPTY_MANIFEST: at least 1 task required".to_string());
    }
    let mut ids = BTreeSet::new();
    for t in tasks {
        if t.id.trim().is_empty() || t.title.trim().is_empty() || t.deliverable_path.trim().is_empty() {
            return Err(format!("INVALID_FIELDS: task '{}' missing required field", t.id));
        }
        // R1: Exactly 1 valid owner
        if t.owners.len() != 1 {
            return Err(format!(
                "OWNER_COUNT_VIOLATION: task '{}' has {} owners (expected 1)",
                t.id,
                t.owners.len()
            ));
        }
        let owner = t.owners[0].as_str();
        if !ALLOWED_OWNERS.contains(&owner) {
            return Err(format!("UNKNOWN_OWNER: '{}' on task '{}'", owner, t.id));
        }
        if !ids.insert(t.id.clone()) {
            return Err(format!("DUPLICATE_TASK_ID: '{}'", t.id));
        }
    }

    // R3: Kahn's algorithm for DAG cycle detection
    let mut in_degree: BTreeMap<String, usize> = ids.iter().map(|id| (id.clone(), 0)).collect();
    let mut adj: BTreeMap<String, Vec<String>> = ids.iter().map(|id| (id.clone(), Vec::new())).collect();

    for t in tasks {
        for dep in &t.depends_on {
            if !ids.contains(dep) {
                return Err(format!("MISSING_DEPENDENCY: '{}' depends on unknown '{}'", t.id, dep));
            }
            if dep == &t.id {
                return Err(format!("DAG_SELF_CYCLE: '{}'", t.id));
            }
            adj.get_mut(dep).unwrap().push(t.id.clone());
            *in_degree.get_mut(&t.id).unwrap() += 1;
        }
    }

    let mut q: VecDeque<String> = in_degree
        .iter()
        .filter_map(|(k, &deg)| if deg == 0 { Some(k.clone()) } else { None })
        .collect();

    let mut topo_order = Vec::with_capacity(tasks.len());
    while let Some(curr) = q.pop_front() {
        topo_order.push(curr.clone());
        if let Some(neighbors) = adj.get(&curr) {
            for nxt in neighbors {
                let d = in_degree.get_mut(nxt).unwrap();
                *d -= 1;
                if *d == 0 {
                    q.push_back(nxt.clone());
                }
            }
        }
    }

    if topo_order.len() != tasks.len() {
        return Err("DAG_CYCLE_DETECTED: circular task dependency forbidden".to_string());
    }
    Ok(topo_order)
}

// =========================================================================
// 2. System Planner -> Balance Cross-Validator (SPEC-SYS-001 & SPEC-LEAD-001 R5)
// =========================================================================
#[derive(Debug, Clone)]
pub struct VariableStub {
    pub name: String,
    pub owner: String,
    pub value: String,
}

pub fn validate_variable_stubs(
    referenced_in_rules: &[&str],
    system_stubs: &[VariableStub],
    bound_db_variables: &[&str],
) -> Result<(), String> {
    let mut stub_names = BTreeSet::new();
    for s in system_stubs {
        if s.owner != "balance" {
            return Err(format!("STUB_OWNER_MUST_BE_BALANCE: '{}'", s.name));
        }
        if s.value != "TBD" {
            return Err(format!(
                "NON_GOAL_VIOLATION: system stub '{}' fixed value '{}' instead of TBD",
                s.name, s.value
            ));
        }
        stub_names.insert(s.name.as_str());
    }
    for &rvar in referenced_in_rules {
        if !stub_names.contains(rvar) {
            return Err(format!("MISSING_VARIABLE_STUB: '{}' referenced in rule", rvar));
        }
    }
    let db_set: BTreeSet<&str> = bound_db_variables.iter().copied().collect();
    for s in system_stubs {
        if !db_set.contains(s.name.as_str()) {
            return Err(format!("UNBOUND_DB_VARIABLE: '{}' missing in 04_DB", s.name));
        }
    }
    Ok(())
}

// =========================================================================
// 3. Content Planner Quest Validator (SPEC-001 R2~R4)
// =========================================================================
#[derive(Debug, Clone)]
pub struct QuestDraft {
    pub quest_id: String,
    pub quest_type: String, // "main" | "sub" | "daily"
    pub steps_count: usize,
    pub reward_gold_equiv: u32,
    pub reward_budget: u32,
}

pub fn validate_quest_draft(q: &QuestDraft) -> Result<(), String> {
    if q.reward_gold_equiv > q.reward_budget {
        return Err(format!(
            "REWARD_OVER_BUDGET: {} > {}",
            q.reward_gold_equiv, q.reward_budget
        ));
    }
    match q.quest_type.as_str() {
        "daily" => {
            if q.steps_count == 0 || q.steps_count > 3 {
                return Err("DAILY_QUEST_STEPS_EXCEEDED: daily steps must be 1..=3".to_string());
            }
        }
        "main" | "sub" => {
            if !(3..=5).contains(&q.steps_count) {
                return Err("QUEST_STEPS_OUT_OF_RANGE: main/sub steps must be 3..=5".to_string());
            }
        }
        _ => return Err("UNKNOWN_QUEST_TYPE".to_string()),
    }
    Ok(())
}

// =========================================================================
// 4. Leveling Planner Stage Curve Validator (SPEC-LVL-001 R1~R6)
// =========================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageRole {
    Normal,
    Elite,
    Rest,
    Boss,
}

#[derive(Debug, Clone)]
pub struct StageNode {
    pub stage_no: usize,
    pub difficulty: u8, // 1..=10
    pub role: StageRole,
}

pub fn validate_stage_curve(
    expected_count: usize,
    boss_stage_no: usize,
    rest_stage_nos: &[usize],
    stages: &[StageNode],
) -> Result<(), String> {
    if stages.len() != expected_count || expected_count == 0 {
        return Err("STAGE_COUNT_MISMATCH".to_string());
    }
    let mut max_diff = 0u8;
    for s in stages {
        if !(1..=10).contains(&s.difficulty) {
            return Err("DIFFICULTY_OUT_OF_BOUNDS_1_10".to_string());
        }
        if s.difficulty > max_diff {
            max_diff = s.difficulty;
        }
    }

    for (idx, s) in stages.iter().enumerate() {
        if s.stage_no != idx + 1 {
            return Err("STAGE_NUMBER_SEQUENCE_BROKEN".to_string());
        }
        // R3: Boss stage role & chapter max difficulty
        if s.stage_no == boss_stage_no && (s.role != StageRole::Boss || s.difficulty != max_diff) {
            return Err("BOSS_STAGE_NOT_MAX_DIFFICULTY".to_string());
        }
        // R4: Rest stage role & lower difficulty than preceding stage
        if rest_stage_nos.contains(&s.stage_no) {
            if s.role != StageRole::Rest {
                return Err("REST_STAGE_WRONG_ROLE".to_string());
            }
            if idx > 0 && s.difficulty >= stages[idx - 1].difficulty {
                return Err("REST_STAGE_DID_NOT_DROP_DIFFICULTY".to_string());
            }
        }
        // R6: Adjacent increase <= 2
        if idx > 0 && s.difficulty > stages[idx - 1].difficulty {
            let delta = s.difficulty - stages[idx - 1].difficulty;
            if delta > 2 {
                return Err(format!("DIFFICULTY_SPIKE_OVER_2: +{} at stage {}", delta, s.stage_no));
            }
        }
    }

    // R5: No 3 consecutive non-rest stages with identical difficulty
    for win in stages.windows(3) {
        let none_rest = win.iter().all(|x| x.role != StageRole::Rest);
        if none_rest && win[0].difficulty == win[1].difficulty && win[1].difficulty == win[2].difficulty {
            return Err("FLAT_CURVE_3_IDENTICAL_NON_REST_STAGES".to_string());
        }
    }
    Ok(())
}

// =========================================================================
// 5. Balance Planner Deterministic Seed-Fixed Battle Simulator (SPEC-BAL-001)
// =========================================================================
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaId {
    MitigatedV1,   // Commercial RPG mitigated damage
    LinearSpecV1,  // SPEC-BAL-001 R3: max(1, atk - def)
}

#[derive(Debug, Clone)]
pub struct CombatantRow {
    pub id: String,
    pub level: u32,
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub speed: f64, // attacks per second (> 0.0)
}

impl CombatantRow {
    pub fn validate_schema(&self) -> Result<(), String> {
        if self.id.trim().is_empty() || self.level == 0 || self.hp <= 0 || self.atk < 0 || self.def < 0 || self.speed <= 0.0 {
            return Err(format!("SCHEMA_INVALID_COMBATANT: '{}'", self.id));
        }
        Ok(())
    }
}

pub fn calc_damage(atk: i32, def: i32, coeff_permille: u32, formula: FormulaId) -> i32 {
    match formula {
        FormulaId::LinearSpecV1 => (atk - def).max(1),
        FormulaId::MitigatedV1 => {
            let a = (atk.max(0) as u64) * (coeff_permille as u64) / 1000;
            let d = def.max(0) as u64;
            let mitigated = a * 1000 / (1000 + d * 4);
            (mitigated as i32).max(1)
        }
    }
}

/// Zero-dependency deterministic PRNG (SplitMix64) for seed-fixed jitter (+/-10% hit variance)
struct SplitMix64 {
    state: u64,
}
impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn variance_permille(&mut self) -> u32 {
        // Deterministic 900..=1100 permille
        900 + ((self.next_u64() % 201) as u32)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PairSimResult {
    pub avg_ttk_sec: f64,
    pub win_rate: f64,
    pub in_target_band: bool,
}

pub fn simulate_pair_deterministic(
    hero: &CombatantRow,
    monster: &CombatantRow,
    simulations: usize,
    seed: u64,
    formula: FormulaId,
    target_ttk: (f64, f64),
    target_win_rate: (f64, f64),
) -> Result<PairSimResult, String> {
    hero.validate_schema()?;
    monster.validate_schema()?;
    if simulations == 0 {
        return Err("SIMULATIONS_MUST_BE_POSITIVE".to_string());
    }

    let mut rng = SplitMix64::new(seed);
    let hero_interval = 1.0 / hero.speed;
    let mon_interval = 1.0 / monster.speed;

    let mut wins = 0usize;
    let mut total_ttk = 0.0f64;

    for _ in 0..simulations {
        let mut h_hp = hero.hp;
        let mut m_hp = monster.hp;
        let mut next_h = hero_interval;
        let mut next_m = mon_interval;
        let mut elapsed;

        loop {
            if next_h <= next_m {
                elapsed = next_h;
                let var = rng.variance_permille();
                let base_d = calc_damage(hero.atk, monster.def, 1000, formula);
                let dmg = ((base_d as u64 * var as u64) / 1000).max(1) as i32;
                m_hp -= dmg;
                if m_hp <= 0 {
                    wins += 1;
                    break;
                }
                next_h += hero_interval;
            } else {
                elapsed = next_m;
                let var = rng.variance_permille();
                let base_d = calc_damage(monster.atk, hero.def, 1000, formula);
                let dmg = ((base_d as u64 * var as u64) / 1000).max(1) as i32;
                h_hp -= dmg;
                if h_hp <= 0 {
                    break;
                }
                next_m += mon_interval;
            }
        }
        total_ttk += elapsed;
    }

    let avg_ttk = total_ttk / (simulations as f64);
    let win_rate = (wins as f64) / (simulations as f64);
    let in_band = avg_ttk >= target_ttk.0
        && avg_ttk <= target_ttk.1
        && win_rate >= target_win_rate.0
        && win_rate <= target_win_rate.1;

    Ok(PairSimResult {
        avg_ttk_sec: avg_ttk,
        win_rate,
        in_target_band: in_band,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_lead_dag_rejects_cycles_and_multi_owners() {
        let valid = vec![
            TaskSpec {
                id: "T1".into(),
                title: "PRD".into(),
                owners: vec!["pd".into()],
                depends_on: vec![],
                deliverable_path: "01_PRD.md".into(),
            },
            TaskSpec {
                id: "T2".into(),
                title: "System".into(),
                owners: vec!["system".into()],
                depends_on: vec!["T1".into()],
                deliverable_path: "02_GDD.md".into(),
            },
        ];
        assert!(validate_task_dag(&valid).is_ok());

        let cyclic = vec![
            TaskSpec {
                id: "T1".into(),
                title: "A".into(),
                owners: vec!["system".into()],
                depends_on: vec!["T2".into()],
                deliverable_path: "a.md".into(),
            },
            TaskSpec {
                id: "T2".into(),
                title: "B".into(),
                owners: vec!["balance".into()],
                depends_on: vec!["T1".into()],
                deliverable_path: "b.md".into(),
            },
        ];
        assert!(validate_task_dag(&cyclic).is_err());
    }

    #[test]
    fn ac_system_stubs_enforce_tbd_and_db_binding() {
        let stubs = vec![VariableStub {
            name: "REQ_COST_GOLD".into(),
            owner: "balance".into(),
            value: "TBD".into(),
        }];
        assert!(validate_variable_stubs(&["REQ_COST_GOLD"], &stubs, &["REQ_COST_GOLD"]).is_ok());

        let illegal_fixed = vec![VariableStub {
            name: "REQ_COST_GOLD".into(),
            owner: "balance".into(),
            value: "500".into(),
        }];
        assert!(validate_variable_stubs(&["REQ_COST_GOLD"], &illegal_fixed, &["REQ_COST_GOLD"]).is_err());
    }

    #[test]
    fn ac_content_and_leveling_curve_invariants() {
        let daily_ok = QuestDraft {
            quest_id: "Q-1".into(),
            quest_type: "daily".into(),
            steps_count: 3,
            reward_gold_equiv: 450,
            reward_budget: 500,
        };
        assert!(validate_quest_draft(&daily_ok).is_ok());

        let curve = vec![
            StageNode { stage_no: 1, difficulty: 2, role: StageRole::Normal },
            StageNode { stage_no: 2, difficulty: 3, role: StageRole::Normal },
            StageNode { stage_no: 3, difficulty: 5, role: StageRole::Elite },
            StageNode { stage_no: 4, difficulty: 2, role: StageRole::Rest },
            StageNode { stage_no: 5, difficulty: 4, role: StageRole::Normal },
            StageNode { stage_no: 6, difficulty: 6, role: StageRole::Boss },
        ];
        assert!(validate_stage_curve(6, 6, &[4], &curve).is_ok());

        // Spike +3 must fail
        let bad_spike = vec![
            StageNode { stage_no: 1, difficulty: 2, role: StageRole::Normal },
            StageNode { stage_no: 2, difficulty: 6, role: StageRole::Boss },
        ];
        assert!(validate_stage_curve(2, 2, &[], &bad_spike).is_err());
    }

    #[test]
    fn ac_balance_simulator_100pct_deterministic_and_min_damage_1() {
        assert_eq!(calc_damage(10, 9999, 1000, FormulaId::LinearSpecV1), 1);
        assert_eq!(calc_damage(10, 99999, 1000, FormulaId::MitigatedV1), 1);

        let hero = CombatantRow {
            id: "H1".into(),
            level: 5,
            hp: 150,
            atk: 24,
            def: 10,
            speed: 1.0,
        };
        let mon = CombatantRow {
            id: "M1".into(),
            level: 5,
            hp: 140,
            atk: 19,
            def: 8,
            speed: 0.85,
        };
        let r1 = simulate_pair_deterministic(
            &hero,
            &mon,
            1000,
            42,
            FormulaId::MitigatedV1,
            (8.0, 15.0),
            (0.85, 0.95),
        )
        .unwrap();
        let r2 = simulate_pair_deterministic(
            &hero,
            &mon,
            1000,
            42,
            FormulaId::MitigatedV1,
            (8.0, 15.0),
            (0.85, 0.95),
        )
        .unwrap();
        assert_eq!(r1, r2, "Same seed=42 must produce bit-identical TTK and win_rate");
    }
}

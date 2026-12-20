use super::*;

#[test]
fn binary_and_unchanged_file_payloads_use_decoded_lengths() {
    // Signed exit status, 2 stdout bytes, 1 stderr byte, 2-byte name, 3 file bytes.
    assert_eq!(
        observation_bytes("output 0 00ff ff c3a9 00ff11").unwrap(),
        12
    );
    assert_eq!(observation_bytes("output -1 - 626164").unwrap(), 7);
    assert!(observation_bytes("output 0 bogus -").is_err());
}

fn fixture(plan: &Plan) -> Lab<'_> {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("
        CREATE TABLE runs(id INTEGER PRIMARY KEY,status,learner,revision,parent,seed,referee,compiler,target,teacher,starters,exam,learner_ms,compile_ms);
        CREATE TABLE commands(run,spec,snapshot,isolated,budget,seconds);
        CREATE TABLE grades(id INTEGER PRIMARY KEY,run);
        CREATE TABLE steps(grade,case_no,step,seen,mismatch);
        CREATE TABLE probes(run,n,answer);
        CREATE TABLE observations(run);
        INSERT INTO grades VALUES(10,5),(11,5);
        INSERT INTO steps VALUES(10,1,1,0,''),(10,2,1,1,'stdout'),(11,1,1,0,'exit'),(11,2,1,0,'');
        INSERT INTO probes VALUES(5,1,'output -1 - 626164'),(5,2,'output 0 ff -');
        INSERT INTO observations VALUES(3);
    ").unwrap();
    let w = &plan.worlds["tivra"];
    let learner = "spindle_iv";
    for id in 1..=6 {
        db.execute("INSERT INTO runs VALUES (?1,'ready',?2,?3,?4,1,'runner','compiler',?5,?6,?7,?8,17,990)",
            params![id,learner,plan.learners[learner],if id==1 {None}else{Some(42)},w.command,w.teacher,w.starters,w.exam]).unwrap();
        let folder = if id == 4 { "worlds/lodem" } else { &w.folder };
        db.execute(
            "INSERT INTO commands VALUES (?1,?2,?3,?4,4,300)",
            params![
                id,
                serde_json::json!({"folder":folder}).to_string(),
                digest("input -"),
                id != 2
            ],
        )
        .unwrap();
    }
    Lab {
        db,
        plan,
        learner,
        runner: "runner".into(),
        compiler: "compiler".into(),
        run: false,
    }
}

#[test]
fn exact_parent_isolation_world_and_live_data_only() {
    let mut plan: Plan = serde_json::from_str(include_str!("plan.json")).unwrap();
    plan.worlds.get_mut("tivra").unwrap().cases = 2;
    let mut lab = fixture(&plan);
    let w = &plan.worlds["tivra"];
    assert_eq!(lab.lookup(w, None, 4).unwrap().unwrap().id, 1);
    assert!(lab.lookup(w, Some(42), 8).unwrap().is_none());
    assert!(lab.lookup(w, Some(43), 4).unwrap().is_none());
    let t = lab.get("tivra", Some(42), 4).unwrap().unwrap();
    assert_eq!(t.id, 5);
    assert_eq!(
        t.cost,
        Cost {
            calls: 2,
            bytes: 12,
            ms: 17
        }
    );
    assert_eq!(t.steps, vec![Some(true), None]);
    lab.db
        .execute("UPDATE runs SET revision='changed' WHERE id>=5", [])
        .unwrap();
    assert!(lab.lookup(w, Some(42), 4).unwrap().is_none());
}

#[test]
fn corrupt_traces_and_truncated_exams_stop_scoring() {
    let p = serde_json::from_str(include_str!("plan.json")).unwrap();
    let lab = fixture(&p);
    assert!(read_trial(&lab.db, 5, 10, 4, 17, 3).is_err());
    assert!(read_trial(&lab.db, 5, 10, 1, 17, 2).is_err());
    lab.db.execute("DELETE FROM probes WHERE n=1", []).unwrap();
    assert!(read_trial(&lab.db, 5, 10, 4, 17, 2).is_err());
}

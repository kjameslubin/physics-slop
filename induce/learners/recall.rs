// Exact replay baseline. No task-specific rules or cross-run memory.
fn learn(
    starters: Vec<Input>,
    ask: &mut dyn FnMut(Input) -> Output,
    _: Vec<u8>,
    _: u64,
) -> Submission {
    let mut source = String::from("fn run(i:Input)->Output {\nmatch i.frame().as_str() {\n");
    for input in starters.into_iter().take(64) {
        let request = input.frame();
        let answer = ask(input).frame();
        source += &format!("{request:?} => Output::parse({answer:?}).unwrap(),\n");
    }
    source += "_ => Output{exit_code:3,files:i.files,..Output::default()}\n}}";
    Submission { source, memory: Vec::new() }
}

// Appended to a submitted function by the referee.
fn receive() -> String {
    let mut line=String::new();
    assert!(std::io::stdin().read_line(&mut line).unwrap()>0);
    line
}
fn send(line:String) {
    use std::io::Write;
    println!("{}",line);
    std::io::stdout().flush().unwrap();
}
#[cfg(learning)]
static QUERY_BUDGET: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
#[cfg(learning)]
fn query_budget() -> usize {
    *QUERY_BUDGET.get().unwrap()
}
// The host returns the actual input before its output. Never attach an
// answer from a recording to the learner's discarded suggestion.
#[cfg(learning)]
fn observe_pair(proposed: GuestInput) -> (GuestInput, api::Output) {
    send(format!("pair {}", proposed.frame()));
    let actual = GuestInput::parse(&receive()).unwrap();
    (actual, api::Output::parse(&receive()).unwrap())
}
#[cfg(learning)]
fn main(){
    let start=receive();
    let mut p=start.split_whitespace();
    assert_eq!(p.next(),Some("start"));
    let seed=p.next().unwrap().parse().unwrap();
    let memory=api::bytes(p.next().unwrap()).unwrap();
    let n:usize=p.next().unwrap().parse().unwrap();
    QUERY_BUDGET.set(p.next().unwrap().parse().unwrap()).unwrap();
    let examples=(0..n).map(|_|GuestInput::parse(&receive()).unwrap()).collect();
    let mut ask=|req:GuestInput|{
        send(req.frame());
        api::Output::parse(&receive()).unwrap()
    };
    let result:api::Submission=submission::entry(examples,&mut ask,memory,seed);
    send(format!("submit {} {}",api::hex(result.source.as_bytes()),api::hex(&result.memory)));
}
#[cfg(not(learning))]
fn main(){
    let input=GuestInput::parse(&receive()).unwrap();
    let result:api::Output=submission::entry(input);
    send(result.frame());
}

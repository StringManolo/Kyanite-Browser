fn main() {
    let out = kyanite_js::eval_to_string("6 * 7").expect("QuickJS failed");
    assert_eq!(out, "42");
    println!("QuickJS OK: {out}");
}

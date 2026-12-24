// `--cfg=ci` is the book's custom conditional-compilation option from
// "Conditional Compilation". Declaring it here keeps rustc's `unexpected_cfgs`
// lint quiet without enabling the cfg in ordinary builds, and applies to every
// target in the package.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(ci)");
}

use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("Hello Dappr!"); // Equivalent to: dapp.title("Hello Dappr!");
    subtitle!("Data apps in Rust made easy."); // Equivalent to: dapp.subtitle("Data apps in Rust made easy.");
    let input = dapp.text_input("What's your name?");
    text!("Hello, {}!", input.value()); // Equivalent to: dapp.text(live!("Hello, {}!", input.value()));
}

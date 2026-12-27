//! Aplica un parche a una ROM: parchar <rom> <parche o .zip> <salida>.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let parches = nsui_core::parches::abrir(&a[2], &std::fs::read(&a[2])?)?;
    std::fs::write(&a[3], nsui_core::parches::aplicar(&std::fs::read(&a[1])?, &parches[0].1)?)?;
    println!("{} ({} en el archivo)", parches[0].0, parches.len());
    Ok(())
}

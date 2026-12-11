// SOUS-PROGRAMMES
fn maximum(a: i32, b: i32) -> i32
// BUT : renvoyer le plus grand chiffre entre les 2 donnés
{
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    let a = 10;
    let b = 20;

    let max = maximum(a, b);
    println!("{max}")
}

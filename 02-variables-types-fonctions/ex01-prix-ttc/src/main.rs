// SOUS-PROGRAMMES
fn prix_ttc(prix: f64, taux: f64) -> f64
// BUT : Calculer le prix TTC selon un prix de base et un taux
{
    prix * (1.0 + taux)
}

fn main() {
    let prix = 100.0;
    let taux = 0.20;

    let prix_ttc = prix_ttc(prix, taux);
    println!("{prix_ttc}")
}

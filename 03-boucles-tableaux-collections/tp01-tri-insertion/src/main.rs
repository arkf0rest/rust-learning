// SOUS-PROGRAMMES
fn insertion_valeur(tab: &mut [i32], ici: usize)
// BUT : Insérer la valeur à la bonne place dans le tableau
{
    // VARIABLES
    let sauvegarde = tab[ici];
    let mut i: usize = ici;
    let sa_place: usize;

    // TRAITEMENTS
    while i > 0 && tab[i - 1] > sauvegarde {
            tab[i] = tab[i - 1];
            i -= 1;
    }

    sa_place = i;
    tab[sa_place] = sauvegarde;
}

fn main () {
    const LG_TAB: usize = 10;
    let mut tab: [i32; LG_TAB] = [5, 4, 8, 7, 3, 9, 1, 0, 2, 6]; 
    let mut ici = 1;

    while ici < LG_TAB {
        insertion_valeur(&mut tab, ici);
        ici += 1;
    }

    println!("{:?}", tab);
}
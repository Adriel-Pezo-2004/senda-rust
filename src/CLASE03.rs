fn publicar(mut titulo: String) -> String {
    titulo.push_str(" disponible");
    titulo
}

pub fn ejecutar() {
    let borrador = String::from("Estudio");
    let publicado = publicar(borrador);
    println!("{publicado}");
    //println!("{borrador}")
}

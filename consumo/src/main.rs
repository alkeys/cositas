use serde::Deserialize;
use serde_json::value::Index;
use std::collections::BTreeMap;
//para leer el json desde local
use std::{fs, usize};

#[derive(Deserialize, Debug)]
struct Datos {
    results: Vec<usuario>,
}

#[derive(Deserialize, Debug)]
struct usuario {
    name: name,
    email: String,
    location: location,
    picture: picture,
}
#[derive(Deserialize, Debug)]
struct name {
    first: String,
    last: String,
}
#[derive(Deserialize, Debug)]
struct location {
    city: String,
    country: String,
}
#[derive(Deserialize, Debug)]
struct picture {
    large: String,
    medium: String,
    thumbnail: String,
}

fn main() {
    let data = fs::read_to_string("data.json").expect("No se pudo leer el archivo");
    let data: Datos = serde_json::from_str(&data).expect("No se pudo parsear el JSON");

let MapaDeUsuarios: BTreeMap<i32, usuario> =
    data.results
    .into_iter()
    .enumerate()
    .map(|(index, usuario)| (index as i32, usuario))
    .collect();


    //mostar el id 1
    let usuario_1:Option<&usuario> = MapaDeUsuarios.get(&1);
     println!("{:#?}", usuario_1);
}

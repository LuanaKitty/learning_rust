fn main() {
    //tuples são uma forma de representar duas datas(ou mais) relacionadas, por exemplo:
    let tup: (i8, char, u16) = (12, 'b', 120);
    //a variavel tup é trada como um unico elemento, então toda sua data esta relatada uma a outra
    //para pegar elemento individuais podemos quebrar a tuple assim:
    let (x, y, z) = tup;
    println!("o valor de y é: {y}");
    //tambem podemos acessar pontos da tuple usado .index, por exemplo:
    let other_tup: (i8, u8, &str) = (0, 225, ":3");
    let zero = other_tup.0;
    let maxu8 = other_tup.1;
    let sillyFace = other_tup.2;
    println!("{zero}, {maxu8}, {sillyFace}");
}


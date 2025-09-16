fn main(){
    println!("confira o valor de x(i8) em outras funções");
    outra_funcao(5);
    println!("outra_funcao com valor diferente:");
    outra_funcao(78);

    println!("mais outra função com dois valores (ainda i8)");
 mais_outra_funcao(34, 79);

println!("##declarações-e-expressões##");
let u = 6;
}

fn outra_funcao(x: i8){
    println!("o valor de x é {}", x);
}

fn mais_outra_funcao(t: i8, r: i8) {
    println!("o valor de t é: {}", t);
    println!("o valor de r é: {}", r);
}

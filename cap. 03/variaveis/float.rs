fn main() {
    //pontos flutuantes são parecidos com inteiros, mas con conotações diferentes, enquanto um inteiro
    //cresce em tamanho conforme sua arquitetura muda, um flutuante cresce em sua precisão, o inteiro
    //f32 é chamado de precisão unica e o inteiro f64 é chamado de dupla precisão, por exemplo
    let prescuni: f32 = std::f32::MAX; // define o maior valo possivel para f32
    let dupres: f64 = std::f64::MAX; //define o maior valor possivel para f64
    println!("{prescuni}");
    println!("{dupres}");
    //de novo, como pdrão prefira o mais simples a não ser que voce PRECISE da maior precisão
}

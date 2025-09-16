fn main() {
    //os int são numeros inteiros,sem nem um tipo de fração e existem alguns tipos de inteiros
    //difrentes em rust

    let _int1: i8; //int assinado de 8 bits -128 ate 127
    let _int2: i16; // int assinado de 16 bits -32,768 ate 32,767
    let _int3: i32; // int assinado de 32 bits -2,147,483,648 ate  2,147,483,647
    let _int4: i64; // int assinado de 64 bits -9,223,372,036,854,775,808 ate 9,223,372,036,854,775,807
    let _int10: isize; // int assinado de 16 bits (32 ou 64 bits normalmente)
    let _int5: u8; // int não-assinado de 8 bits 0 ate 255
    let _int6: u16; // int não-assinado de 16 bits 0 ate 65,535
    let _int7: u32; // int não-assinado de 32 bits 0 ate 4,294,967,295
    let _int8: u64; // int não-assinado de 64 bits 0 ate 18,446,744,073,709,551,615
    let _int11: usize; // int não-assinado de tamanho de arquitetura (32 ou 64 bits normamente)

    //tambem tmos inteiros com valores mais altos que o padrão, mas esses não são recomendados
    //normalmente
    let igrande: i128;
    let ugrande: u128; // para comparação, esse vai de 0 ate 3.4028237e+38

    //como voce pode perceber, a mudanca de bit faz com que a quantidade que um
    //inteiro segura creça
    //mas isso funciona um pouco diferente com os não-assinados

    //mas afinal, qual a diferença entre ie u?
    //enquanto i segura um byte para assinar a variavel u usa as 8 para a data, fazendo assim com
    //que as variaveis com u não possam segurar numeros menores que 0 contudo consigam guardar em
    //numeros possitivos o dobro do que variaveis assinadas (i)
    //
    //
    //
    //exitem tambem diferenças com que se calculam variaveis
    // calculo de i: /(2^(n-1)) - 2^(n-1)\ - 1 onde n = bits, por exemplo i8 = (2^(n-1)) ate 2^(n-1)
    // calculo de u: /2^n - 1\ onde n = bits, por exemplo u8 = 2^8 - 1
    //
    // existem tambem diversas formas de guardar um inteiro:
    //
    //decimal
    let exint1: u16 = 10_000;
    //o rust aceita _ onde seria a divisão decasa centesimal em inteiros
    //para fazer o codigo mais legivel, contudo isso não se reflete no
    //output
    //
    //hex
    let exint2: u16 = 0xff;
    //
    //octal
    let exint3: u16 = 0o77;
    //
    //binario
    let exint4: u16 = 0b1111_0000;
    //
    //byte(apenas u8)
    let exint5: u8 = b'A';
    //vamos conferir os valores dos inteiros
    println!("{exint1}"); // 10000
    println!("{exint2}"); // 255
    println!("{exint3}"); // 63
    println!("{exint4}"); // 240
    println!("{exint5}"); // 65

    //é importante tambem entender o conceito de int overflow, quando um u/iX vai alem do que ele
    //aguenta ele volta para o seu menor pornto, por exemplo, m u8 com valor de 256 é um u com o
    //valor inteiro de 0, ja um i8 com valor de 128 é um i8 com valor de -127 e isso vai para todas
    //as variaveis, 16, 32, 64 e 128
}

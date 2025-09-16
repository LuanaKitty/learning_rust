fn main() {
    //arrays em rust são formas de juntar varios numeros em uma unica variavel, por exemplo
    let arr = [78, 99, 80];
    //regras todo array:
    //começa com o index 0 (index são as casa do array, sendo assim, 70 esta no
    //index 0, 99 no index 1 e 81 no index 2)
    //
    //você não pode acessar uma casa inexistente do array, como nesse caso a casa 3
    //
    //mostrando como o index funciona:
    let index = 0; //cria um variavel para acessar os indexes do array, essa variavel que é por
                   //padrão um i32
    println!("{}", arr[index]); //printa o valor no index 0 do array, no caso 78, vamos fazer um
                                //shadowing no index para pegar outro numero

    let index = 2; //acessa o segundo index agora
    println!("{}", arr[index]);

    //uma forma de definir os tipos de ints de um array é:
    let array: [u32; 8] = [78, 99, 32, 12, 67, 89, 100, 93];
    //acabamos de criar 8 casas de array com todas sendo não-assinadas de 32 bits
    println!("{}", array[index]); //acessando o index 2 (32), do array com o index de novo
}

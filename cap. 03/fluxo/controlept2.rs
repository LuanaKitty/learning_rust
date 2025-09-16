fn main() {

    //loops();
letif();
ifpar();
condicoes();
}
//-------------------------------------------------------------------------//
fn condicoes(){
let cond = true;
if cond {
    println!("condição é true");
}
else{
    println!("condição é false");
}
}
//-------------------------------------------------------------------------//
fn ifpar(){
   let numero = 5;
let par: bool;
   if numero % 2 == 0{
  par = true;
   }
else{
    par = false;
   }

if par == true{
    println!("{numero} é par");
}
else{
    println!("{numero} é impar");
}

}
//-----------------------------------------------------//
fn letif(){
let condicao = true;
let numero = if condicao {
   34 
} else{
    90 // ele sempre procura a variavel baseada no primeiro caso, então qualquer coisa que não um
       //numero aqui resulta em um error 
};
println!("numero é: {numero}");
    
}
fn loops(){
    loop{
        println!("loop!");
    }
}

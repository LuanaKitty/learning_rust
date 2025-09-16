fn main(){
conta();
liftoff();
indxcll();
indexcallvar();
revfor();
}

fn revfor(){
    for number in (1..8).rev(){
        println!("{number}!");
    }
    println!("NUMBERS ENDED");
}

fn indxcll(){
let b = [2, 7, 89, 50];

for element in b{
    println!("the value is: {element}");
}

}

fn indexcallvar(){
    let a = [12, 78, 90, 21, 90];
        let mut index = 0;
    while index < 5 {
        println!("the number is: {}", a[index]);
        index += 1;
    }
}


fn liftoff(){
    let mut numero = 3;
    
    while numero != 0{
        println!("{numero}!!");
        numero -= 1;
    }
    println!("LIFTOFF!");
}


fn conta(){
    let mut conta = 0;
    'contando: loop{
 println!("contador = {conta}");
 let mut resto = 30;
        loop{
            println!("resto = {resto}");
            if resto == 10 {break;}
            if conta == 2 {break 'contando};
            resto -= 1;
        }
        conta += 1;
    }
    println!("contador final = {conta}");
    

}

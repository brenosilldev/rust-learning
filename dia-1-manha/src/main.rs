
//Definindo uma função que recebe três parâmetros do tipo i16 e retorna um valor do mesmo tipo
// fn interproduct(a: i16, b: i16, c: i16) -> i16 {
//     return a * b + b * c + c * a;
// }

//inferencia de tipos: o compilador consegue inferir o tipo dos parâmetros e do retorno da função
// fn takes_u32(x: u32) {
//     println!("u32: {x}");
// }

// fn takes_i8(y: i8) {
//     println!("i8: {y}");
// }


//fibonacci sequence
fn fib(n: u32) -> u32 {
    if n < 2 {
        // println!("Caso base: fib({}) = {}", n, n);
        n
    } else {
        // println!("Calculando fib({})", n);
        // println!("fib({}) = {}", n, fib(n - 1) + fib(n - 2));
        fib(n - 1) + fib(n - 2)
    }
} 

// Explicado ifs e else ifs
fn print_values() {

    let x = 10;
    if x == 0 {
        println!("zero!");
    } else if x < 100 {
        println!("grande");
    } else {
        println!("enorme");
    }

    let size = if x < 20 { "pequeno" } else { "grande" };
    println!("tamanho do número: {}", size);
}


fn print_while_loop() {
    let mut x = 200;
    while x >= 10 {
        x = x / 2;
        println!("X final: {x}");
    }
}

fn main() {

    // println!("result: {}", interproduct(120, 10, 191));

    // let x = 10;
    // let y = 20;

    // takes_u32(x);
    // takes_i8(y);

    print_values();
    print_while_loop();
    println!("Fibonacci de 20: {}", fib(20));
}
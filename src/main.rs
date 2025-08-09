use std::env;

fn main() {
	
	//collect command line arguemnts into a vector
	let args: Vec<String> = env::args().collect();
	
	//Check if any arguments were provided
	if args.len() < 2 {
		println!("Usage: {} <argument1> <argument2> ...",args[0]);
		return ;
	}
	//Print the program name (first argument)
	println!("Program name: {}",args[0]);
	
	//print all arguments
	println!("Arguments provided");
	for(i,arg) in args.iter().enumerate().skip(1){
		println!(" Arg {}:{}",i,arg);
    //println!("Hello, world!");
	}
}

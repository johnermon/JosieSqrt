use std::arch::asm;

fn main() {
    println!("{}", calculate_sqrt(200.0))
}
fn calculate_sqrt(input:f32) -> f32{
    let mut out:f32 = f32::default();
    let half = 0.5f32;
    let epsilon = f32::EPSILON;
    unsafe{
        //i know x87 instructions are pure legacy compatibility nonsense and not useful for modern cpus with sse but i used it anyway.
        asm!(
            //BLOCK CONSTRUCTS THE OPTIMAL INITIAL GUESS FROM THE INPUT
            "MOV {temp:e}, DWORD PTR [{input}]", //moves the content of the input var into the guess register
            "SHR {temp:e}, 23",//shifts guess right
            "SUB {temp:e}, 127",//subtracts bias 127 from the value
	        "AND {temp:e}, 0xFF",//uses bitmask 0xFF to isolate the exponent bits
            "SHR {temp:e}, 1",//shifts right by one to divide by 2
            "ADD {temp:e}, 127",//adds 127 to restore exponent bias
            "SHL {temp:e}, 23",//shifts value back left 23 bits
            "MOV DWORD PTR [{guess}], {temp:e}",//moves temp back into guess for the fpu to access

            //FPU LOAD BLOCK, LOADS ALL THE VARIABLES INTO THE FPU ONCE
            "FINIT",//sets fpu stack back to default state.
            "FLD DWORD PTR [{half}]",//push half constant into the fpu stack
            "FLD DWORD PTR [{epsilon}]",//push f32 epsilon into fpu stack
            "FLD DWORD PTR [{input}]",//push input into the fpu stack
            "FABS",//gets the absolute value of the input
            "FMUL ST(1),  ST(0)",//multiples epsilon and input, popping the top. this creates constant for comparisons done in the future 
            "FLD DWORD PTR [{guess}]",//push the guess into the fpu stack

            //COMPARISON LOGIC WHILE LOOP
            "2:",//jump point for loop
            "FLD ST(1)",//copies input to top of stack
            "FLD ST(1)",//copies guess to top of stack
            "FMUL ST(0), ST(0)",//multiplies guess by guess
            "FSUBRP ST(1), ST(0)",//subtract input from the result of the last calculation, pops top of stack
            "FABS",//takes the absolute value of the last calculation
            "FCOMIP ST(0), ST(3)",//compares current calc to the comparison constant calculated earlier, popping top of stack
            "JBE 3f",//if current value is less than the comparison break loop

            //ARITHMATIC
            "FLD ST(0)",//pushes guess to top of stack
            "FLD ST(2)",//pushes input to top of stack
            "FDIV ST(0), ST(1)",//divides input by guess
            "FADDP ST(1), ST(0)",//adds result to guess, pops the stack
            "FMUL ST(0),  ST(4)",//multiplies the result by 0.5
            "FSTP ST(1)",//overwrites the previous guess value on the stack with the result, popping the top
            "JMP 2b",//jumps back to beginnign of comparison logic

            //OUTPUT
            "3:",//the break point for the loop
            "FST DWORD PTR [{guess}]",//stores the result of fpu calculation in output variable
            
            temp = out(reg)_,//scratch register for the initial guess calculation
            guess = in(reg)&mut out,//contains a pointer to the output variable
            input = in(reg)&input, //contains a pointer to the input variable

            //note, due to the way in which the x87 fpu works you cant create constants and directly store them from a register into the fpu,
            //or to create values directly into the fpu. this is the most direct way to get the constants I want into the fpu for the calculations.
            //architecturally this is because the x87 fpu used to be a coprocessor that was a seperate chip entirely from the 8086 cpu. therefore
            //it couldnt share contents of the registers of the cpu directly with the fpu, it needed memory as an intermediate.
            half = in(reg)& half,//sends a pointer to 0.5f32 as a constant into a register
            epsilon = in(reg)& epsilon,//sends a pointer to epsilon for f32 into the register

            //preserve flags because program directly uses cpu flags for loop. cant have compiler mucking with the flags here and breaking the logic.
            options(preserves_flags),
        );
    }
    out
}
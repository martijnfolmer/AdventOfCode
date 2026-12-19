#include <stdio.h>  // Headers are like libraries or other modules.

// Todo : read txt file.
// Todo : read from other file
/*
 * multi line comments
 *
 * When running this ,we compile towars a .exe, which is an executable file, which we can run
 *
 */

int main(void) { // The main funciton ,entry for any C program, int before is basically that it returns an int
    printf("Hello, World!\n");
    return 0;   // return 0 ends the program
}



/*
 * Create a C sample library
 *
 * Helper functions : read, write, create files.  https://www.w3schools.com/c/c_files.php
 * Helper functions : random numbers
 * Helper functions : hash tables
 * Helper functions : A*, dijkstra, BFS,
 *
 *
 * Data types :
 * int
 * float
 * char
 *
 * printf("%d", myNum);
 *
 * change datatype with using (float) in front of something to turn it into a float
 *
 * const for constants
 *
 * if else if else
 *
 * shorthand if else statement:
 * (time < 18) ? printf("Good day.") : printf("Good evening.");
 *
 * switch() {
 *  case x:
 *  case z:
 *  break
 *  case y:
 *  break;
 *  default:
 * }
 *
 * Pointers = where we are storing a certain piece of memory:
 * int myAge = 43;
 * printf("%p", &myAge); // Outputs 0x7ffe5367e044
 *
 *
 * Using & in front of a variable gets us the place where it is stored in memory, and allows us
 * Pointer is a variable that stores the memory address of another variable as its value
 *
 *
 * int myAge = 43;     // An int variable
 * int* ptr = &myAge;  // A pointer variable, with the name ptr, that stores the address of myAge
 * Type of the pointer has to match the type of the thing we are pointing at
 *
 * if we use *pointer, we can output the value of the thing we are pointing at
 *
 *
 * Functions:
 * void myFunction() {
 *      printf("I just got executed!\n");
 *  }
 *
 *  char name[] is just a string.
 *  void myFunction(char name[], int age) {
 *    printf("Hello %s. You are %d years old.\n", name, age);
 *  }
 *
 * Passing by refreren
 * void addTen(int *x) {
 *     x = *x + 10;
 * }
 *
 * int myNum = 5;
 * addTen(&myNum);
 *
 *  Adding inline is something that means we call it directly instead of a normal function call, slightly sped up
 *  Never use it for :
 *      recursive functions
 *      functions that are rarely called
 *      large functions
 *  static inline int add(int a, int b) {
 *      return a + b;
 *  }
 *
 *
 * Function pointers are a thing, we can call the memory adress of a function and call it.
 *
 *
*
*/
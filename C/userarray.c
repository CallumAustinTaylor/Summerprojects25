//malloc() is used for memory allocation. 
//Reserves space for the size number of int.
//int *arr = malloc(size * sizeof(int));
//free(arr) will clean up the memory allocated to arr, preventing memory leaks. 

#include <stdio.h>
#include <stdlib.h>

int main() {
	int innum;
	printf("Input five numbers.\n");
	int *arr = malloc(5 * sizeof(int));
	printf("Input 1 = ");
	if(scanf("%d", &arr[0]) != 1) {
		printf("Try again.\n");
		scanf("%d", &arr[1]);
	}
	printf("Input 2 = ");
	if(scanf("%d", &arr[1]) != 1){
		printf("Try again.\n");
		scanf("%d", &arr[1]);
	}
	printf("Input 3 = ");
	if(scanf("%d", &arr[2]) != 1) {
		printf("Try again.\n");
		scanf("%d", &arr[2]);
	}
	printf("Input 4 = ");
	if(scanf("%d", &arr[3]) != 1) {
		printf("Try again.\n");
		scanf("%d", &arr[3]);
	} 
	printf("Input 5 = ");
	if(scanf("%d", &arr[4]) != 1) {
		printf("Try again.\n");
		scanf("%d", &arr[4]);
	} 		
	printf("Which number would you like to recall?\n");
	scanf("%d", &innum);
	if(innum == 1){
		printf("Input 1 = %d\n", arr[0]);
	} else if(innum == 2) {
		printf("Input 2 = %d\n", arr[1]);
	} else if(innum == 3) {
		printf("Input 3 = %d\n", arr[2]);
	} else if(innum == 4) {
		printf("Input 4 = %d\n", arr[3]);
	} else if(innum == 5) {
		printf("Input 5 = %d\n", arr[4]);
	} else {
		printf("Not a valid input. Try again.\n");
	}
	free(arr);
	return 0;
}

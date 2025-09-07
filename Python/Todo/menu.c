#include <stdlib.h>
#include <Python.h>

int main() {
	Py_Initialize();

	int  choice;
	choice = 0;
	printf("Welcome to Todo. Here are your options:\n1) Make a new reminder\n2) Recall a reminder)\n3) Remove a reminder\n");
	scanf("%d", &choice);
	if (choice == 1){
		mkreminder()
	} else if (choice == 2) {
		recallreminder()
	} else if (choice == 3) {
		rmreminder()
	} else {
		printf("\nThe number you've imput is not a valid option. Please try another:");
		scanf("%d", choice);
	}
	return 0
}

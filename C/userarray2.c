#include <stdio.h>
#include <stdlib.h>

int main() {
	int number, choice, choicem, i, index_to_delete;
	//number is the amount indexed.
	//choice is the number that the user wants repeated.
	//choicem is the choice the user states for the menu.
	choicem = 0;
	char responsen;
	//responsen is the response to a Y/N question.
	printf("Hello! How many numbers would you like to store?\n");
	scanf("%d", &number);
	int *num = malloc(number * sizeof(int));
	for (i = 0; i < number; i++){
		printf("Input %d = ", i + 1);
		scanf("%d", &num[i]);
	}
	//i is the block that holds the number in the array.
	while (choicem == 0) {
		printf("Your options are:\n1)Read numbers back.\n2)Delete an indexed number.\n3)Exit the program.\n");
		scanf("%d", &choicem);
		if (choicem == 1 || responsen == 'y' || responsen == 'Y') {
			printf("Which input would you like returned?");
			scanf("%d", &choice);
			printf("Your stored number was %d\n", num[choice - 1]);
			choicem = 0;
		}
		if (choicem == 2) {
			printf("Which index would you like to remove?\n");
			scanf("%d", &index_to_delete);
			for (i = index_to_delete - 1; i == number - 1; i++) {
				while (index_to_delete > number || index_to_delete < 1) {
					printf("The number input was not indexed. Try again.\n");
					scanf("%d", &index_to_delete);
				}
				num[i] = num[i + 1];
				number--;
				num = realloc(num, number * sizeof(int));
				int *temp = realloc(num, number * sizeof(int));
				if (temp == NULL) {
					// Realloc failed, original `num` is still valid
					printf("Memory reallocation failed!\n");
					free(num); // optional: clean up before exiting
					return 1;  // or handle however you'd like
}
				num = temp; // Only update pointer if realloc succeeded
				choicem = 0;
// There's a bug here where deleting the same index twice crashes.
// Also need to figure the validation stuff out.
				}
		}
		if (choicem == 3) {
			free(num);
			return 0;
		}
		if (choicem > 3 || choicem < 0) {
			printf("That's not a valid option. Please try again.\n");
		choicem = 0;
		}
	}
}

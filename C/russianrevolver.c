#include <stdio.h>
#include <time.h>
#include <stdlib.h>

int main() {
	srand(time(NULL));
	int guess;
	int secret = rand() % 6 + 1;
	printf("Welcome! Guess the number between one and six!\n");
	scanf("%d", &guess);
	while(guess != secret) {
		if(guess < secret) {
			printf("Gotta try higher!\n");
		}else {
			printf("Bit lower than that!\n");
		}
		scanf("%d", &guess);
	}
	printf("That's it!\n");
}

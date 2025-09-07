#include <stdio.h>
#include <string.h>

int main() {
	char answer[4];
	printf("Is David Hession gay\n");
	scanf("%s", answer);
	while(1) {
	if(strcmp(answer, "yes") == 0) {
		printf("Correct!!!\n");
			break;
		} else {
			printf("Try again.\n");
			scanf("%s", answer);
		}
	}
	return 0;
}

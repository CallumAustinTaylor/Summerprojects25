#include <stdio.h>

int main() {
	char name[50];
	printf("Hello, user. What's your name?\n");
	fgets(name, sizeof(name), stdin);
	printf("Hello, %s!", name);
}

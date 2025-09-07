#include <stdio.h>

int main() {
	int a, b, temp;
	printf("Give me a number.");
	scanf("%d", &a);
	printf("Give me one more number.");
	scanf("%d", &b);
	temp = a;
	a = b;
	b = temp;
	printf("a = %d, b = %d\n", a, b);
}

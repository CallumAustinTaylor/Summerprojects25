#include <stdio.h>

void swap(int *x, int *y){
	int temp;
	temp = *x;
	*x = *y;
	*y = temp;
}

int main() {
	int a, b;
	a = 5;
	b = 10;
	printf("Before the swap:\n a = %d\n b = %d\n", a, b);
	swap(&a, &b);
	printf("After the swap:\n a = %d\n b = %d\n", a, b);
}

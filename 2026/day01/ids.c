#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX 1000

int count[MAX];
int sorted[MAX];

int compare(const void *arg_a, const void *arg_b) {
	int a = *((int*)arg_a);
	int b = *((int*)arg_b);

	if(count[a] > count[b]) return 1;
	if(count[a] < count[b]) return -1;
	return 0;
}

int main(void) {
	memset(count, 0, sizeof(count));
	for(int i = 0; i < MAX; ++i) sorted[i] = i;

	int current;
	while(scanf("%d", &current) == 1) ++count[current];
	qsort(sorted, MAX, sizeof(int), &compare);

	printf("Part1: %d x %d x %d = %d\n", sorted[MAX-1], sorted[MAX-2], sorted[MAX-3], sorted[MAX-1] * sorted[MAX-2] * sorted[MAX-3]);

	int skip = 0;
	while(count[sorted[skip]] == 0) ++skip;
	printf("Part2: %d x %d x %d = %d\n", sorted[skip+0], sorted[skip+1], sorted[skip+2], sorted[skip+0] * sorted[skip+1] * sorted[skip+2]);

	return 0;
}

/*
 * Reads QEMU's "-d exec,nochain" log, which names every block of code as it
 * runs, and prints each pair of consecutive blocks once. The log is gigabytes,
 * so it is read through a pipe and not by coverage.py itself.
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SLOTS	(1u << 22)	/* far more than the pairs in a test image */

static uint64_t	seen[SLOTS];

int main( int argc, char **argv )
{
	FILE		*log = (argc > 1)? fopen(argv[1], "r"): stdin;
	char		line[512];
	uint32_t	prev = 0, used = 0;

	if ( log == NULL ) { perror("edges"); return 1; }
	while ( fgets(line, sizeof(line), log) != NULL ) {
		char		*field;
		uint32_t	pc, i;
		uint64_t	pair;

		if ( strncmp(line, "Trace", 5) != 0 || (field = strchr(line, '/')) == NULL ) continue;
		pc = (uint32_t)strtoul(field + 1, NULL, 16);
		pair = (uint64_t)prev << 32 | pc;
		prev = pc;
		if ( pair == 0 ) continue;
		for ( i = (uint32_t)(pair * 0x9E3779B97F4A7C15u >> 42); seen[i] != pair; i = (i + 1) % SLOTS ) {
			if ( seen[i] == 0 ) {
				if ( ++used > SLOTS / 2 ) { fprintf(stderr, "edges: table full\n"); return 1; }
				seen[i] = pair;
				printf("%x %x\n", (unsigned)(pair >> 32), (unsigned)pc);
				break;
			}
		}
	}
	return 0;
}

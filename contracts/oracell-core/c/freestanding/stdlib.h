#ifndef ORACELL_FREESTANDING_STDLIB_H
#define ORACELL_FREESTANDING_STDLIB_H

#include <stddef.h>

void *malloc(size_t size);
void free(void *ptr);
void abort(void);

#endif

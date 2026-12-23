# Builds the demo from every object in OBJS. Header edges come from the compiler (-MMD).
# On Windows: make PROG=demo.exe
PROG   := demo
CC     := gcc
CFLAGS := -std=c11 -Wall -Wextra -Wpedantic
OBJS   := main.o filter.o

$(PROG): $(OBJS)
	$(CC) $(OBJS) -o $@

%.o: %.c
	$(CC) $(CFLAGS) -MMD -MP -c $< -o $@

.PHONY: clean
clean:
	rm -f $(PROG) $(OBJS) $(OBJS:.o=.d)

-include $(OBJS:.o=.d)

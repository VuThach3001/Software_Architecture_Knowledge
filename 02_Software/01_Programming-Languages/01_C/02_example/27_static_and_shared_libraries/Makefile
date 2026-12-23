# Build files for note 27. The shared version needs Linux (ELF, soname, symbolic links).
CFLAGS = -std=c11 -Wall -Wextra -Wpedantic

.PHONY: static shared clean

# the archive is named directly: with -lfilter the linker would prefer a .so
static: main.o libfilter.a
	$(CC) main.o libfilter.a -o demo_static

libfilter.a: mean.o clip.o
	$(AR) rcs $@ $^

# -fPIC for the library code, a soname inside the file, two links on disk
shared: main.o mean.c clip.c
	$(CC) $(CFLAGS) -fPIC -shared -Wl,-soname,libfilter.so.1 mean.c clip.c -o libfilter.so.1.0
	ln -sf libfilter.so.1.0 libfilter.so.1
	ln -sf libfilter.so.1 libfilter.so
	$(CC) main.o -L. -lfilter -Wl,-rpath,'$$ORIGIN' -o demo_shared

main.o mean.o clip.o: filter.h

clean:
	$(RM) *.o *.a libfilter.so* demo_static demo_shared

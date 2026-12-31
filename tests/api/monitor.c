/*
 * The debug monitor: tm_sprintf()'s formats, and console input and output.
 */
#include "test.h"

static UB	out[128];

static int same( const UB *got, const char *want )
{
	while ( *want != '\0' && *got == (UB)*want ) { got++; want++; }
	return *got == (UB)*want;
}

#define FORMATS(want, ...) do { \
		INT n_ = tm_sprintf(out, __VA_ARGS__); \
		CHECK(same(out, want)); \
		EQ(n_, sizeof(want) - 1); } while (0)
#define F(s)	((const UB*)(s))

static void numbers( void )
{
	FORMATS("0 42 -42", F("%d %i %d"), 0, 42, -42);
	FORMATS("-2147483648 4294967295", F("%d %u"), (INT)0x80000000, 0xffffffffU);
	FORMATS("beef BEEF 777", F("%x %X %o"), 0xbeef, 0xbeef, 0777);
	FORMATS("0x1f 0X1F 017 0", F("%#x %#X %#o %#x"), 31, 31, 15, 0);
	FORMATS("+5 +0 -5  5", F("%+d %+d %+d % d"), 5, 0, -5, 5);
	FORMATS("[   42][42   ][00042][-0042]", F("[%5d][%-5d][%05d][%05d]"), 42, 42, 42, -42);
	FORMATS("[00007][  007][]", F("[%.5d][%5.3d][%.0d]"), 7, 7, 0);
	FORMATS("[   9][9   ]", F("[%*d][%*d]"), 4, 9, -4, 9);
	FORMATS("[005]", F("[%.*d]"), 3, 5);
	FORMATS("-1 65535 123456", F("%hd %hu %ld"), 0xffff, 0xffff, 123456);
}

static void strings( void )
{
	FORMATS("plain text", F("plain text"));
	FORMATS("[abc][  abc][abc  ][ab]", F("[%s][%5s][%-5s][%.2s]"), "abc", "abc", "abc", "abc");
	FORMATS("[x][  y]", F("[%c][%3c]"), 'x', 'y');
	FORMATS("0x20000000 0", F("%p %p"), (void*)0x20000000, (void*)0);
	FORMATS("100% q", F("100%% %q"));
	FORMATS("end ", F("end %"));
	/* As the C did: a precision longer than the string pads with zeros */
	FORMATS("[000abc]", F("[%.10s]"), "abc");
}

static void output( void )
{
	static UB	got[64];
	INT		n;

	tm_captured = 0;
	tm_capture = got;
	n = tm_printf(F("a=%d\n"), 7);
	tm_putchar('b');
	tm_putstring(F("c\nd"));
	tm_capture = NULL;
	got[tm_captured] = '\0';

	EQ(n, 4);
	CHECK(same(got, "a=7\r\nbc\r\nd"));
}

static void input( void )
{
	static UB	echo[64], line[16];
	INT		c, len, cancelled;

	tm_captured = 0;
	tm_capture = echo;

	tm_input = F("Z");
	c = tm_getchar(1);
	tm_input = F("hi\r");
	len = tm_getline(line);
	CHECK(same(line, "hi"));
	tm_input = F("no\003");
	cancelled = tm_getline(line);

	tm_input = NULL;
	tm_capture = NULL;
	echo[tm_captured] = '\0';

	EQ(c, 'Z');
	EQ(len, 2);
	EQ(cancelled, -1);
	CHECK(same(line, "no"));
	CHECK(same(echo, "hi\r\nno\003"));	/* a LF is added after CR */
}

const TEST monitor_tests[] = {
	{ "monitor sprintf numbers", numbers },
	{ "monitor sprintf strings", strings },
	{ "monitor output", output },
	{ "monitor input", input },
	{ NULL, NULL }
};

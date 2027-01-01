/*
 * Interrupt nesting and priority boundaries.
 *
 * Interrupt levels count down in urgency: a handler is preempted only by an
 * interrupt of a smaller level. Level 1 is the most urgent level that may call
 * the kernel, and is the system timer's.
 */
#include "test.h"

#define LOW	9
#define MID	6
#define HIGH	3

static void	(*body[3])( void );
static const UINT irq[3] = { ARCH_IRQ_1, ARCH_IRQ_2, ARCH_IRQ_3 };
static volatile INT	depth, max_depth, ran[3];

static void handler( UINT intno )
{
	INT	i;

	arch_irq_clear(intno);
	for ( i = 0; i < 2 && irq[i] != intno; i++ );
	if ( ++depth > max_depth ) max_depth = depth;
	ran[i]++;
	if ( body[i] != NULL ) body[i]();
	depth--;
}

static void setup( INT l1, INT l2, INT l3 )
{
	T_DINT	d = { .intatr = TA_HLNG, .inthdr = (FP)handler };
	INT	level[3] = { l1, l2, l3 }, i;

	depth = max_depth = 0;
	for ( i = 0; i < 3; i++ ) {
		body[i] = NULL;
		ran[i] = 0;
		EQ(tk_def_int(irq[i], &d), E_OK);
		EnableInt(irq[i], level[i]);
	}
}

static void teardown( void )
{
	INT	i;

	SetCpuIntLevel(INTLEVEL_EI);
	for ( i = 0; i < 3; i++ ) {
		DisableInt(irq[i]);
		ClearInt(irq[i]);
		EQ(tk_def_int(irq[i], NULL), E_OK);
	}
}

/* ---- Nesting ---- */

static void raise_third( void )	{ trace('b'); arch_irq_trigger(irq[2]); trace('B'); }
static void raise_second( void ){ trace('a'); arch_irq_trigger(irq[1]); trace('A'); }
static void mark_first( void )	{ trace('a'); }
static void mark_third( void )	{ trace('c'); }
static void mark_second( void )	{ trace('b'); }

static void more_urgent_nests( void )
{
	setup(LOW, MID, HIGH);
	body[0] = raise_second;  body[1] = raise_third;  body[2] = mark_third;
	arch_irq_trigger(irq[0]);
	TRACE_IS("abcBA");
	EQ(max_depth, 3);
	teardown();
}

static void equal_and_less_urgent_wait( void )
{
	INT	levels[] = { MID, MID + 1 }, i;

	for ( i = 0; i < 2; i++ ) {
		trace_reset();
		setup(MID, levels[i], HIGH);
		body[0] = raise_second;  body[1] = mark_second;
		arch_irq_trigger(irq[0]);
		TRACE_IS("aAb");
		EQ(max_depth, 1);
		teardown();
	}
}

/* ---- Dispatch from nested handlers ---- */

static ID	sleeper_id;
static void sleeper( INT stacd, void *exinf )
{
	EQ(tk_slp_tsk(TMO_FEVR), E_OK);
	trace('T');
	tk_ext_tsk();
}

static void wake_in_handler( void )
{
	T_RSYS	r;

	trace('b');
	EQ(tk_wup_tsk(sleeper_id), E_OK);
	EQ(tk_ref_sys(&r), E_OK);
	CHECK((r.sysstat & TSS_INDP) != 0);
	trace('B');
}

static void dispatch_waits_for_outermost_return( void )
{
	setup(LOW, HIGH, HIGH);
	body[0] = raise_second;  body[1] = wake_in_handler;
	sleeper_id = spawn(sleeper, HIGH_PRI, 0);
	arch_irq_trigger(irq[0]);
	trace('t');
	/* The woken task runs once both handlers have returned, not between */
	TRACE_IS("abBATt");
	reap(sleeper_id);
	teardown();
}

/* ---- Masking boundaries ---- */

static void mask_level_boundary( void )
{
	INT	mask;

	for ( mask = 2; mask <= 12; mask++ ) {
		setup(mask, mask + 1, mask - 1);
		SetCpuIntLevel(mask);
		EQ(GetCpuIntLevel(), mask);
		arch_irq_trigger(irq[0]);
		arch_irq_trigger(irq[1]);
		arch_irq_trigger(irq[2]);
		EQ(ran[0], 1);		/* at the mask level: taken */
		EQ(ran[1], 0);		/* one less urgent: held */
		EQ(ran[2], 1);
		CHECK(CheckInt(irq[1]));
		SetCpuIntLevel(INTLEVEL_EI);
		__asm__ volatile("nop; nop; nop; nop");
		EQ(ran[1], 1);
		teardown();
	}
}

static void pending_taken_by_urgency( void )
{
	UINT	imask;

	setup(LOW, HIGH, MID);
	body[0] = mark_third;  body[1] = mark_first;  body[2] = mark_second;
	DI(imask);
	arch_irq_trigger(irq[0]);
	arch_irq_trigger(irq[1]);
	arch_irq_trigger(irq[2]);
	EQ(ran[0] + ran[1] + ran[2], 0);
	EI(imask);
	__asm__ volatile("nop; nop; nop; nop");
	TRACE_IS("abc");
	teardown();
}

static void kernel_level_is_masked_by_di( void )
{
	UINT	imask;

	setup(1, 1, 1);
	DI(imask);
	arch_irq_trigger(irq[0]);
	EQ(ran[0], 0);
	EI(imask);
	__asm__ volatile("nop; nop; nop; nop");
	EQ(ran[0], 1);
	teardown();
}

/* Level 0 is above the kernel: where DI() masks by level, it still gets in */
static void level_above_the_kernel( void )
{
	UINT	imask;

	setup(0, HIGH, HIGH);
	DI(imask);
	arch_irq_trigger(irq[0]);
	EQ(ran[0], ARCH_LEVEL0_IGNORES_DI);
	EI(imask);
	__asm__ volatile("nop; nop; nop; nop");
	EQ(ran[0], 1);
	teardown();
}

static void spin_over_ticks( void )
{
	SYSTIM	start, now;
	INT	i;

	EQ(tk_get_otm(&start), E_OK);
	for ( i = 0; i < 2000000; i++ ) {
		EQ(tk_get_otm(&now), E_OK);
		if ( now.lo - start.lo >= 3 * TICK_MS ) return;
	}
	CHECK(!"the timer did not interrupt the handler");
}

static void timer_preempts_a_handler( void )
{
	setup(LOW, HIGH, HIGH);
	body[0] = spin_over_ticks;
	arch_irq_trigger(irq[0]);
	EQ(ran[0], 1);
	teardown();
}

const TEST interrupt_tests[] = {
	{ "interrupts: a more urgent one nests", more_urgent_nests },
	{ "interrupts: equal or less urgent ones wait", equal_and_less_urgent_wait },
	{ "interrupts: dispatch waits for the outermost return", dispatch_waits_for_outermost_return },
	{ "interrupts: mask level boundary", mask_level_boundary },
	{ "interrupts: pending ones are taken by urgency", pending_taken_by_urgency },
	{ "interrupts: level 1 is masked by DI", kernel_level_is_masked_by_di },
	{ "interrupts: level 0 and DI", level_above_the_kernel },
	{ "interrupts: the timer preempts a handler", timer_preempts_a_handler },
	{ NULL, NULL }
};

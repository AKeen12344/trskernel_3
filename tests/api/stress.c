/*
 * Randomized tests, repeatable from a seed.
 *
 * model: random calls that never wait, checked against a simple model of what
 * each object holds.
 *
 * scheduling: tasks of random priorities use the synchronization objects while
 * a handler interferes, and what must always hold is checked as they go.
 *
 * The normal run does a little of each. "make soak" sets STRESS_SEED,
 * STRESS_SEEDS and STRESS_ROUNDS to do much more.
 */
#include "test.h"

#ifndef STRESS_SEED
#define STRESS_SEED	1
#endif
#ifndef STRESS_SEEDS
#define STRESS_SEEDS	2
#endif
#ifndef STRESS_ROUNDS
#define STRESS_ROUNDS	60
#endif

/* xorshift; each user has its own state, so one does not disturb another */
static UW next( UW *state, UW range )
{
	UW	x = *state;

	x ^= x << 13;
	x ^= x >> 17;
	x ^= x << 5;
	*state = x;
	return x % range;
}

/* ---- Random calls against a model ---- */

#define SEM_MAX		5
#define BLOCKS		4
#define MSG_MAX		16
#define QUEUE_MAX	32

static void model_run( UW seed )
{
	T_CSEM	cs = { .sematr = TA_TFIFO, .isemcnt = 2, .maxsem = SEM_MAX };
	T_CFLG	cf = { .flgatr = TA_TFIFO | TA_WMUL, .iflgptn = 0 };
	T_CMPF	cp = { .mpfatr = TA_TFIFO | TA_RNG0, .mpfcnt = BLOCKS, .blfsz = 16 };
	T_CMBF	cm = { .mbfatr = TA_TFIFO, .bufsz = 128, .maxmsz = MSG_MAX };
	ID	sem, flg, mpf, mbf;
	UW	state = seed, pattern = 0;
	INT	count = 2, held = 0, head = 0, queued = 0, step, i;
	void	*block[BLOCKS];
	struct { UB size, tag; } msg[QUEUE_MAX];
	UB	buf[MSG_MAX];

	CREATED(sem, tk_cre_sem(&cs));
	CREATED(flg, tk_cre_flg(&cf));
	CREATED(mpf, tk_cre_mpf(&cp));
	CREATED(mbf, tk_cre_mbf(&cm));

	for ( step = 0; step < STRESS_ROUNDS * 20; step++ ) {
		INT	n = 1 + next(&state, 3);
		UINT	bits = 1U << next(&state, 8), got;

		switch ( next(&state, 9) ) {
		case 0:
			EQ(tk_sig_sem(sem, n), count + n > SEM_MAX ? E_QOVR : E_OK);
			if ( count + n <= SEM_MAX ) count += n;
			break;
		case 1:
			EQ(tk_wai_sem(sem, n, TMO_POL), count >= n ? E_OK : E_TMOUT);
			if ( count >= n ) count -= n;
			break;
		case 2:
			EQ(tk_set_flg(flg, bits), E_OK);
			pattern |= bits;
			break;
		case 3:
			EQ(tk_clr_flg(flg, ~bits), E_OK);
			pattern &= ~bits;
			break;
		case 4:
			got = 0;
			EQ(tk_wai_flg(flg, bits, TWF_ORW | TWF_BITCLR, &got, TMO_POL),
					(pattern & bits) ? E_OK : E_TMOUT);
			if ( pattern & bits ) {
				EQ(got, pattern);
				pattern &= ~bits;
			}
			break;
		case 5:
			EQ(tk_get_mpf(mpf, &block[held], TMO_POL), held < BLOCKS ? E_OK : E_TMOUT);
			if ( held < BLOCKS ) held++;
			break;
		case 6:
			if ( held == 0 ) break;
			i = next(&state, held);
			EQ(tk_rel_mpf(mpf, block[i]), E_OK);
			block[i] = block[--held];
			break;
		case 7: {
			INT	size = 1 + next(&state, MSG_MAX);
			ER	er;

			if ( queued == QUEUE_MAX ) break;
			for ( i = 0; i < size; i++ ) buf[i] = (UB)(step + i);
			er = tk_snd_mbf(mbf, buf, size, TMO_POL);
			/* How much fits depends on the kernel's headers, so a
			   full buffer is accepted as long as it is not empty */
			if ( er == E_TMOUT ) { CHECK(queued > 0); break; }
			EQ(er, E_OK);
			msg[(head + queued) % QUEUE_MAX].size = size;
			msg[(head + queued) % QUEUE_MAX].tag = (UB)step;
			queued++;
			break;
		}
		case 8:
			if ( queued == 0 ) {
				EQ(tk_rcv_mbf(mbf, buf, TMO_POL), E_TMOUT);
				break;
			}
			EQ(tk_rcv_mbf(mbf, buf, TMO_POL), msg[head].size);
			for ( i = 0; i < msg[head].size; i++ ) EQ(buf[i], (UB)(msg[head].tag + i));
			head = (head + 1) % QUEUE_MAX;
			queued--;
			break;
		}
	}

	{
		T_RSEM	rs;
		T_RFLG	rf;
		T_RMPF	rp;

		EQ(tk_ref_sem(sem, &rs), E_OK);	EQ(rs.semcnt, count);
		EQ(tk_ref_flg(flg, &rf), E_OK);	EQ(rf.flgptn, pattern);
		EQ(tk_ref_mpf(mpf, &rp), E_OK);	EQ(rp.frbcnt, BLOCKS - held);
	}
	EQ(tk_del_sem(sem), E_OK);
	EQ(tk_del_flg(flg), E_OK);
	EQ(tk_del_mpf(mpf), E_OK);
	EQ(tk_del_mbf(mbf), E_OK);
}

static void model( void )
{
	INT	i;

	for ( i = 0; i < STRESS_SEEDS; i++ ) model_run(STRESS_SEED + i * 7919);
}

/* ---- Random scheduling ---- */

#define WORKERS		8
#define UNITS		3	/* of the shared semaphore */

static ID	worker_id[WORKERS], res_sem, res_mtx, ev_flg, noise_cyc;
static volatile INT	sem_holders, mtx_holders, finished;
/* Set from before a worker asks for a unit or the mutex until it has given it
   back, so that it may own one without having counted it yet */
static volatile INT	busy[WORKERS];
static UW	noise_state;

/* The running task is never less urgent than a task that is ready */
static void check_scheduling( INT me )
{
	T_RTSK	self, other, again;
	INT	i;

	for ( i = 0; i < WORKERS; i++ ) {
		if ( i == me ) continue;
		EQ(tk_ref_tsk(TSK_SELF, &self), E_OK);
		if ( tk_ref_tsk(worker_id[i], &other) != E_OK ) continue;
		EQ(tk_ref_tsk(TSK_SELF, &again), E_OK);
		if ( self.tskpri != again.tskpri ) continue;	/* changed while looking */
		if ( other.tskstat == TTS_RDY ) CHECK(other.tskpri >= self.tskpri);
	}
}

static void check_inheritance( void )
{
	T_RMTX	m;
	T_RTSK	self, waiter;

	EQ(tk_ref_mtx(res_mtx, &m), E_OK);
	EQ(m.htsk, tk_get_tid());
	if ( m.wtsk == 0 ) return;
	EQ(tk_ref_tsk(TSK_SELF, &self), E_OK);
	if ( tk_ref_tsk(m.wtsk, &waiter) != E_OK ) return;
	if ( (waiter.tskstat & TTS_WAI) != 0 ) CHECK(self.tskpri <= waiter.tskpri);
}

/* A wait ends in one of these ways; anything else is a fault */
static int wait_ok( ER er )
{
	CHECK(er == E_OK || er == E_TMOUT || er == E_RLWAI);
	return er == E_OK;
}

static void worker( INT me, void *exinf )
{
	UW	state = (UW)me * 2654435761U + (UW)(UINT)exinf + 1;
	INT	round;
	UINT	got;

	for ( round = 0; round < STRESS_ROUNDS; round++ ) {
		TMO	tmout = next(&state, 3) * TICK_MS;

		switch ( next(&state, 9) ) {
		case 0:
			busy[me] = 1;
			if ( !wait_ok(tk_wai_sem(res_sem, 1, tmout)) ) break;
			CHECK(++sem_holders <= UNITS);
			if ( next(&state, 2) ) tk_dly_tsk(1);
			check_scheduling(me);
			sem_holders--;
			EQ(tk_sig_sem(res_sem, 1), E_OK);
			break;
		case 1:
			busy[me] = 1;
			if ( !wait_ok(tk_loc_mtx(res_mtx, tmout)) ) break;
			EQ(mtx_holders++, 0);
			check_inheritance();
			if ( next(&state, 2) ) tk_dly_tsk(TICK_MS);
			check_inheritance();
			mtx_holders--;
			EQ(tk_unl_mtx(res_mtx), E_OK);
			break;
		case 2:
			wait_ok(tk_wai_flg(ev_flg, 1U << next(&state, 4),
					TWF_ORW | TWF_BITCLR, &got, tmout));
			break;
		case 3:
			EQ(tk_set_flg(ev_flg, 1U << next(&state, 4)), E_OK);
			break;
		case 4:
			wait_ok(tk_slp_tsk(tmout));
			break;
		case 5: {
			ER	er = tk_wup_tsk(worker_id[next(&state, WORKERS)]);
			CHECK(er == E_OK || er == E_OBJ || er == E_QOVR);
			break;
		}
		case 6:
			EQ(tk_chg_pri(TSK_SELF, HIGH_PRI + 1 + next(&state, 8)), E_OK);
			break;
		case 7:
			EQ(tk_rot_rdq(TPRI_RUN), E_OK);
			break;
		case 8: {	/* of one that may be waiting for a mutex */
			ER	er = tk_chg_pri(worker_id[next(&state, WORKERS)],
						HIGH_PRI + 1 + next(&state, 8));
			CHECK(er == E_OK || er == E_OBJ);
			break;
		}
		}
		busy[me] = 0;
		check_scheduling(me);
	}
	finished++;
	tk_ext_tsk();
}

/* A worker can be killed without losing what it counts if it holds nothing:
   it has not asked, or it is still waiting to be given. Call with dispatching
   disabled */
static int may_kill( INT i )
{
	T_RTSK	t;

	if ( !busy[i] ) return 1;
	return tk_ref_tsk(worker_id[i], &t) == E_OK && (t.tskstat & TTS_WAI) != 0
		&& (t.tskwait == TTW_SEM || t.tskwait == TTW_MTX);
}

/* From a handler: release waits, wake and signal, at times of its choosing */
static void noise( void *exinf )
{
	ID	victim = worker_id[next(&noise_state, WORKERS)];

	switch ( next(&noise_state, 3) ) {
	case 0:	tk_rel_wai(victim);	break;
	case 1:	tk_wup_tsk(victim);	break;
	case 2:	tk_set_flg(ev_flg, 1U << next(&noise_state, 4));	break;
	}
}

static void scheduling_run( UW seed )
{
	T_CSEM	cs = { .sematr = TA_TPRI, .isemcnt = UNITS, .maxsem = UNITS };
	T_CMTX	cm = { .mtxatr = TA_INHERIT };
	T_CFLG	cf = { .flgatr = TA_TPRI | TA_WMUL, .iflgptn = 0 };
	T_CCYC	cc = { .cycatr = TA_HLNG | TA_STA, .cychdr = (FP)noise, .cyctim = TICK_MS };
	UW	state = seed;
	T_RSEM	rs;
	T_RMTX	rm;
	INT	i, guard, restarts = 0;

	sem_holders = mtx_holders = finished = 0;
	noise_state = seed | 1;
	CREATED(res_sem, tk_cre_sem(&cs));
	CREATED(res_mtx, tk_cre_mtx(&cm));
	CREATED(ev_flg, tk_cre_flg(&cf));

	/* Less urgent than the test, until it waits for them below */
	for ( i = 0; i < WORKERS; i++ ) {
		T_CTSK	c = { .tskatr = TA_HLNG | TA_RNG0, .task = (FP)worker,
				.itskpri = LOW_PRI + next(&state, 3), .stksz = 1024,
				.exinf = (void*)seed };
		CREATED(worker_id[i], tk_cre_tsk(&c));
		busy[i] = 0;
	}
	for ( i = 0; i < WORKERS; i++ ) EQ(tk_sta_tsk(worker_id[i], i), E_OK);
	CREATED(noise_cyc, tk_cre_cyc(&cc));

	for ( guard = 0; finished < WORKERS && guard < STRESS_ROUNDS * 20; guard++ ) {
		tk_dly_tsk(TICK_MS);
		/* Now and then, kill one and start it again */
		if ( restarts < 4 && next(&state, 4) == 0 ) {
			i = next(&state, WORKERS);
			EQ(tk_dis_dsp(), E_OK);
			if ( may_kill(i) && tk_ter_tsk(worker_id[i]) == E_OK ) {
				busy[i] = 0;
				EQ(tk_sta_tsk(worker_id[i], i), E_OK);
				restarts++;
			}
			EQ(tk_ena_dsp(), E_OK);
		}
	}
	EQ(finished, WORKERS);		/* nothing is stuck */

	EQ(tk_del_cyc(noise_cyc), E_OK);
	for ( i = 0; i < WORKERS; i++ ) reap(worker_id[i]);
	EQ(tk_ref_sem(res_sem, &rs), E_OK);	EQ(rs.semcnt, UNITS);	EQ(rs.wtsk, 0);
	EQ(tk_ref_mtx(res_mtx, &rm), E_OK);	EQ(rm.htsk, 0);		EQ(rm.wtsk, 0);
	EQ(tk_del_sem(res_sem), E_OK);
	EQ(tk_del_mtx(res_mtx), E_OK);
	EQ(tk_del_flg(ev_flg), E_OK);
}

static void scheduling( void )
{
	INT	i;

	for ( i = 0; i < STRESS_SEEDS; i++ ) {
		tm_printf((UB*)"# seed %u\n", (UINT)(STRESS_SEED + i * 7919));
		scheduling_run(STRESS_SEED + i * 7919);
	}
}

const TEST stress_tests[] = {
	{ "random calls match the model", model },
	{ "random scheduling keeps its invariants", scheduling },
	{ NULL, NULL }
};

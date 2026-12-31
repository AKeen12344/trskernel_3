/*
 * msdrvif, the simple driver interface the sample drivers are built on.
 */
#include <tk/tkernel.h>
#include "../../device/common/drvif/msdrvif.h"
#include "test.h"

static T_MSDI	*msdi;
static ID	opened, closed, last_event;
static UINT	open_mode;
static W	last_start, last_size;
static INT	result;

static ER open_fn( ID devid, UINT omode, T_MSDI *p ) { opened = devid; open_mode = omode; return E_OK; }
static ER close_fn( ID devid, UINT option, T_MSDI *p ) { closed = devid; return E_OK; }
static INT read_fn( T_DEVREQ *req, T_MSDI *p )
{
	last_start = req->start;
	last_size = req->size;
	req->asize = (p == msdi && p->dmsdi.exinf == &result)? 3: -1;
	return result;
}
static INT write_fn( T_DEVREQ *req, T_MSDI *p ) { last_start = req->start; req->asize = req->size; return result; }
static INT event_fn( INT evttyp, void *evtinf, T_MSDI *p ) { last_event = evttyp; return 7; }

static void describe( T_DMSDI *d, const char *name )
{
	INT	i;

	for ( i = 0; i < L_DEVNM; i++ ) d->devnm[i] = 0;
	for ( i = 0; name[i] != '\0'; i++ ) d->devnm[i] = name[i];
	d->exinf = &result;
	d->drvatr = 0;
	d->devatr = TDK_UNDEF;
	d->nsub = 0;
	d->blksz = 1;
	d->openfn = open_fn;
	d->closefn = close_fn;
	d->readfn = read_fn;
	d->writefn = write_fn;
	d->eventfn = event_fn;
}

static void requests( void )
{
	T_DMSDI	d;
	T_IDEV	idev;
	ID	dd;
	SZ	asize;
	UB	buf[4];

	describe(&d, "msda");
	msdi = NULL;
	EQ(msdi_def_dev(&d, &idev, &msdi), E_OK);
	CHECK(msdi != NULL && msdi->devid > 0 && msdi->dmsdi.exinf == &result);

	dd = tk_opn_dev((UB*)"msda", TD_UPDATE);
	CHECK(dd > 0);
	EQ(opened, msdi->devid);
	EQ(open_mode, TD_UPDATE);

	result = E_OK;
	asize = 0;
	EQ(tk_srea_dev(dd, 5, buf, 4, &asize), E_OK);
	EQ(last_start, 5);
	EQ(last_size, 4);
	EQ(asize, 3);
	EQ(tk_swri_dev(dd, -100, buf, 2, &asize), E_OK);	/* attribute data */
	EQ(last_start, -100);
	EQ(asize, 2);

	result = E_IO;				/* the driver's error reaches the caller */
	EQ(tk_srea_dev(dd, 0, buf, 1, &asize), E_IO);

	EQ(tk_evt_dev(msdi->devid, 3, NULL), 7);
	EQ(last_event, 3);

	EQ(tk_cls_dev(dd, 0), E_OK);
	EQ(closed, msdi->devid);
	EQ(msdi_del_dev(msdi), E_OK);
	EQ(tk_opn_dev((UB*)"msda", TD_READ), E_NOEXS);
}

static void missing_functions( void )
{
	T_DMSDI	d;
	T_IDEV	idev;
	ID	dd;
	SZ	asize;
	UB	buf[4];

	describe(&d, "msdb");
	d.openfn = NULL;
	d.closefn = NULL;
	d.readfn = NULL;
	d.eventfn = NULL;
	d.blksz = 0;				/* no device specific data */
	EQ(msdi_def_dev(&d, &idev, &msdi), E_OK);

	dd = tk_opn_dev((UB*)"msdb", TD_UPDATE);
	CHECK(dd > 0);
	result = E_OK;
	EQ(tk_srea_dev(dd, -1, buf, 1, &asize), E_NOSPT);	/* no read function */
	EQ(tk_swri_dev(dd, 0, buf, 1, &asize), E_NOSPT);	/* no block size */
	EQ(tk_swri_dev(dd, -1, buf, 1, &asize), E_OK);
	EQ(tk_evt_dev(msdi->devid, 3, NULL), E_OK);
	EQ(tk_cls_dev(dd, 0), E_OK);
	EQ(msdi_del_dev(msdi), E_OK);
}

static void bad_registration( void )
{
	T_DMSDI	d;
	T_IDEV	idev;
	T_MSDI	*p = NULL;

	describe(&d, "");
	CHECK(msdi_def_dev(&d, &idev, &p) < E_OK);
	CHECK(p == NULL);

	describe(&d, "msdc");			/* the pointer is optional */
	EQ(msdi_def_dev(&d, &idev, NULL), E_OK);
	CHECK(tk_def_dev((UB*)"msdc", NULL, NULL) > E_OK);	/* the device ID */
}

const TEST msdrvif_tests[] = {
	{ "msdrvif requests", requests },
	{ "msdrvif missing functions", missing_functions },
	{ "msdrvif registration", bad_registration },
	{ NULL, NULL }
};

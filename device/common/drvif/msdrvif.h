/*
 *----------------------------------------------------------------------
 *    Device Driver for μT-Kernel 3.0
 *
 *    Copyright (C) 2020 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2020/10/21.
 *
 *----------------------------------------------------------------------
 */


/*
 *	msdrvif.h
 *
 *	mSDI: Simple Device driver I/F layer for micro T-Kernel
 */

#ifndef	__DEVICE_MSDI_H__
#define	__DEVICE_MSDI_H__

/*
 * Device registration information
 */
typedef struct S_MSDI	T_MSDI;

typedef struct {
	void *exinf;
	UB devnm[L_DEVNM+1];
	ATR drvatr;
	ATR devatr;
	INT nsub;
	INT blksz;
	ER (*openfn)(ID, UINT, T_MSDI*);
	ER (*closefn)(ID, UINT, T_MSDI*);
	INT (*readfn)(T_DEVREQ*, T_MSDI*);
	INT (*writefn)(T_DEVREQ*, T_MSDI*);
	INT (*eventfn)(INT, void*, T_MSDI*);
} T_DMSDI;

struct S_MSDI {
	ID devid;
	FastLock lock;
	T_DMSDI dmsdi;
};


/*
 * Device registration & Delete
 * 
 */
IMPORT ER msdi_def_dev(CONST T_DMSDI *dmsdi, T_IDEV *idev, T_MSDI **p_msdi);
IMPORT ER msdi_del_dev(T_MSDI *msdi);

#endif /* __DEVICE_MSDI_H__ */

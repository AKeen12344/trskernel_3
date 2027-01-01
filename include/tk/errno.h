/*
 *----------------------------------------------------------------------
 *    micro T-Kernel 3.00.07.B0
 *
 *    Copyright (C) 2006-2023 by Ken Sakamura.
 *    This software is distributed under the T-License 2.2.
 *----------------------------------------------------------------------
 *
 *    Released by TRON Forum(http://www.tron.org) at 2023/11.
 *
 *----------------------------------------------------------------------
 */

/*
 *	errno.h
 *
 *	micro T-Kernel Error Code
 *
 *	GENERATED from rust/types/src/errno.rs by tools/gen_headers.py.
 *	Do not edit: change the Rust code, or tools/headers/errno.h.in.
 */

#ifndef __TK_ERRNO_H__
#define __TK_ERRNO_H__

#if	TK_SUPPORT_SERCD == TRUE
#error "Sub-error codes (TK_SUPPORT_SERCD) are not supported by the kernel"
#endif

#ifndef _in_asm_source_
#include "tk/typedef.h"

#define MERCD(er)	( (ER)(er) )	/* Main error code */
#endif /* _in_asm_source_ */

#define E_OK		(0)	/* Completed successfully */
#define E_SYS		(-5)	/* System error */
#define E_NOCOP		(-6)	/* Coprocessor disable */
#define E_NOSPT		(-9)	/* Unsupported function */
#define E_RSFN		(-10)	/* Reserved function code number */
#define E_RSATR		(-11)	/* Reserved attribute */
#define E_PAR		(-17)	/* Parameter error */
#define E_ID		(-18)	/* Incorrect ID number */
#define E_CTX		(-25)	/* Context error */
#define E_MACV		(-26)	/* Inaccessible memory/access violation */
#define E_OACV		(-27)	/* Object access violation */
#define E_ILUSE		(-28)	/* Incorrect system call use */
#define E_NOMEM		(-33)	/* Insufficient memory */
#define E_LIMIT		(-34)	/* Exceed system limits */
#define E_OBJ		(-41)	/* Incorrect object state */
#define E_NOEXS		(-42)	/* Object does not exist */
#define E_QOVR		(-43)	/* Queuing overflow */
#define E_RLWAI		(-49)	/* Forcibly release wait state */
#define E_TMOUT		(-50)	/* Polling fail/time out */
#define E_DLT		(-51)	/* Waited object was deleted */
#define E_DISWAI	(-52)	/* Release wait caused by wait disable */
#define E_IO		(-57)	/* Output/input error */
#define E_NOMDA		(-58)	/* No media */
#define E_BUSY		(-65)	/* Busy state */
#define E_ABORT		(-66)	/* Aborted */
#define E_RONLY		(-67)	/* Write protected */

#endif /* __TK_ERRNO_H__ */

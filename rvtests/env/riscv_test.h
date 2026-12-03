// A tiny test environment for our emulator. It replaces the official one,
// which needs CSRs and machine mode, things our CPU doesn't have yet.
#ifndef RISCV_TEST_H
#define RISCV_TEST_H

#define TESTNUM gp                          // the tests keep the current test number in gp
#define RVTEST_RV64U                        // nothing to set up
#define RVTEST_RV32U
#define RVTEST_CODE_BEGIN .text; .global _start; _start:
#define RVTEST_CODE_END
#define RVTEST_PASS li a0, 0; ecall;        // a0 = 0 means every check passed
#define RVTEST_FAIL mv a0, TESTNUM; ecall;  // a0 = number of the check that failed
#define RVTEST_DATA_BEGIN .data;
#define RVTEST_DATA_END

#endif

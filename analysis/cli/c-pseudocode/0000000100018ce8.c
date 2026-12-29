// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100018ce8

void __RNvCs40CL2fjZNU_5delta22current_cli_executable(char (*a0)[16]) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x88 | stack - 0x90 | x23 | x8
  long v2; // stack - 0x90 | x8
  long v3; // stack - 0x78 | x21
  unsigned long v4; // stack - 0x60 | stack - 0x70 | x20
  unsigned long *v5; // stack - 0x50 | x8
  unsigned long v6; // x0
  unsigned long v7; // stack - 0x88 | x23
  unsigned long v8; // stack - 0x80 | x8
  unsigned long v9; // stack - 0x70 | x20
  unsigned long v10; // stack - 0x68 | x22
  unsigned long v11; // stack - 0x58 | stack - 0x68 | x22
  void *v12; // stack - 0x48
  
  __RNvNtCs82bWklYMk3w_3std3env11current_exe(&v3);
  if (v3 == -1) {
    v6 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextReECs40CL2fjZNU_5delta(v9,0x10067b860,0x1a);
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    *(unsigned long *)&(*a0)[8] = v6;
    return;
  }
  __RNvNtNtCs82bWklYMk3w_3std3sys2fs12canonicalize(&v2,v9,v10);
  if (v2 != -1) { // branch-flip
    *(unsigned long *)&v1[8] = v7;
    *(unsigned long *)v1 = v2;
    *a0 = *(unsigned __int128 *)v1;
    *(unsigned long *)a0[1] = v8;
    if (!v3)
      return;
  }
  else {
    v4 = v9;
    v11 = v10;
    v5 = &v4;
    v12 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10072c889,&v5);
    v6 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v7,&v3);
    *(unsigned long *)*a0 = 0xffffffffffffffff;
    *(unsigned long *)&(*a0)[8] = v6;
    if (!v3)
      return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v3,1);
  return;
}
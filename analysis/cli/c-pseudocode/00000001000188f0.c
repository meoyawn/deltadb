// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x1000188f0

void __RNvCs40CL2fjZNU_5delta20request_auth_attempt(long *a0,struct_4 *a1,unsigned long a2,unsigned long a3) // return-dupe x7
{
  char *v1; // x8
  unsigned char v2; // w25
  unsigned long v3; // stack - 0x1a0 | x2 | x21
  char *v4; // sp | stack - 0xf8 | x24 | x8
  long v5; // stack - 0x188
  char *v6; // stack - 0x190
  long v7; // x0 | x8
  unsigned long v8; // stack - 0x198 | x20 | x3
  char v9 [16]; // d0 | q1 | stack - 0x180 | stack - 0xe8
  char v10 [16]; // d1 | q0 | stack - 0x170 | stack - 0xd8
  long v11; // d0 | q1 | stack - 0x160 | stack - 0xc8
  long v12; // d2 | q0 | stack - 0x158 | stack - 0xc0
  long v13; // d1 | q2 | stack - 0x150 | stack - 0xb8
  long v14; // q1 | stack - 0x148 | stack - 0xb0 | x8
  unsigned long v15; // d1 | stack - 0x140 | stack - 0xa8
  unsigned long v16; // q1 | stack - 0x138 | stack - 0xa0
  unsigned long v17; // d0 | stack - 0x130 | stack - 0x98
  unsigned long v18; // q0 | stack - 0x128 | stack - 0x90
  unsigned long v19; // d0 | stack - 0x120 | stack - 0x88
  unsigned long v20; // q0 | stack - 0x118 | stack - 0x80
  unsigned long v21; // d1 | stack - 0x110 | stack - 0x78
  unsigned long v22; // q1 | stack - 0x108 | stack - 0x70
  unsigned long v23; // stack - 0x100 | stack - 0x68 | x9
  void *v24; // d1 | stack - 0x188 | stack - 0xf0 | x0
  char v25 [16]; // q1 | stack - 0x180 | stack - 0xe8
  char v26 [16]; // q0 | stack - 0x170 | stack - 0xd8
  long v27; // d0 | q1 | stack - 0x160 | stack - 0xc8
  long v28; // d2 | q0 | stack - 0x158 | stack - 0xc0
  long v29; // d1 | q2 | stack - 0x150 | stack - 0xb8
  long v30; // q1 | stack - 0x148 | stack - 0xb0 | x8
  unsigned long v31; // d1 | stack - 0xa8
  unsigned long v32; // q1 | stack - 0xa0
  unsigned long v33; // d0 | stack - 0x98
  unsigned long v34; // q0 | stack - 0x90
  unsigned long v35; // d0 | stack - 0x88
  unsigned long v36; // q0 | stack - 0x80
  unsigned long v37; // d1 | stack - 0x78
  unsigned long v38; // q1 | stack - 0x70
  unsigned long v39; // stack - 0x68 | x9
  
  v7 = a1->field_0x0;
  v2 = a1->field_0x29;
  v3 = a2;
  v8 = a3;
  __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v4);
  if (v4 != (unsigned long *)0xfffffffffffffffe) {
    v19 = v35;
    v20 = v36;
    v21 = v37;
    v22 = v38;
    v23 = v39;
    v11 = v27;
    v12 = v28;
    v13 = v29;
    v14 = v30;
    v15 = v31;
    v16 = v32;
    v17 = v33;
    v18 = v34;
    memcpy(&v9,&v25,0x10);
    memcpy(&v10,&v26,0x10);
    v6 = (char *)v4;
    v5 = (long)v24;
    if (v4 != (unsigned long *)0xffffffffffffffff) {
      if (v4 != (unsigned long *)0x8000000000000009) { // branch-flip
        v7 = __RNvCs40CL2fjZNU_5delta17unexpected_result(a2,a3);
        *a0 = -1;
        a0[1] = v7;
        v1 = &((char *)v4)[0x7ffffffffffffffa];
        if (v4 <= (char *)0x8000000000000005)
          v1 = (char *)0x5;
        if (3 < (long)v1) {
          if (v1 == (char *)0x4) {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta(&v5);
            return;
          }
          if (v1 != (char *)0x5)
            return;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v6);
          return;
        }
        if (v1 == (char *)0x2) {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta(&v5);
          return;
        }
        if (v1 != (char *)0x3)
          return;
      }
      else {
        if ((long)v24 <= -1 || v7 == -0x7ffffffffffffff9 & (v2 ^ 1)) {
          *(unsigned long *)&v9[8] = SUB168(*(unsigned __int128 *)v25,8);
          *(unsigned long *)v10 = SUB168(*(unsigned __int128 *)v26,0);
          *(unsigned long *)&v10[8] = SUB168(*(unsigned __int128 *)v26,8);
          a0[4] = *(unsigned long *)&v10[8];
          a0[5] = v27;
          a0[6] = v28;
          a0[7] = v29;
          a0[8] = v30;
          *(unsigned long *)v9 = SUB168(*(unsigned __int128 *)v25,0);
          *a0 = (long)v24;
          a0[1] = *(unsigned long *)v9;
          a0[2] = *(unsigned long *)&v9[8];
          a0[3] = *(unsigned long *)v10;
          return;
        }
        v7 = __RNvCs40CL2fjZNU_5delta17unexpected_result(a2,a3);
        *a0 = -1;
        a0[1] = v7;
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta(&v5);
      return;
    }
    v24 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    v4 = &v3;
    v24 = (long)__RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10072c136,&v4);
  }
  *a0 = -1;
  a0[1] = (long)v24;
  return;
}
// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x1000170c4

void __RNCNvCs40CL2fjZNU_5delta3run0B3_(char *a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5,unsigned long a6)
{
  long v1; // x10 | x8
  unsigned long v2; // stack - 0x158 | stack - 0xc0 | x8
  void *v3 [2]; // stack - 0xc0
  unsigned long v4; // stack - 0x150 | x8
  char v5 [16]; // q1 | stack - 0x148
  unsigned long v6; // d0 | stack - 0x138
  unsigned long v7; // q0 | stack - 0x130
  unsigned long v8; // d1 | stack - 0x128
  unsigned long v9; // q1 | stack - 0x120
  unsigned long v10; // d0 | stack - 0x118
  unsigned long v11; // q0 | stack - 0x110
  unsigned long v12; // d1 | stack - 0x108
  unsigned long v13; // q1 | stack - 0x100
  unsigned long v14; // d0 | stack - 0xf8
  unsigned long v15; // q0 | stack - 0xf0
  unsigned long v16; // d1 | stack - 0xe8
  unsigned long v17; // q1 | stack - 0xe0
  unsigned long v18; // d0 | stack - 0xd8
  unsigned long v19; // q0 | stack - 0xd0
  unsigned long v20; // stack - 0xc8 | x9
  char v21 [16]; // q1 | stack - 0x148 | stack - 0xb0
  unsigned long v22; // d0 | stack - 0x138 | stack - 0xa0
  unsigned long v23; // q0 | stack - 0x130 | stack - 0x98
  unsigned long v24; // d1 | stack - 0x128 | stack - 0x90
  unsigned long v25; // q1 | stack - 0x120 | stack - 0x88
  unsigned long v26; // d0 | stack - 0x118 | stack - 0x80
  unsigned long v27; // q0 | stack - 0x110 | stack - 0x78
  unsigned long v28; // d1 | stack - 0x108 | stack - 0x70
  unsigned long v29; // q1 | stack - 0x100 | stack - 0x68
  unsigned long v30; // d0 | stack - 0x60 | stack - 0xf8
  unsigned long v31; // q0 | stack - 0x58 | stack - 0xf0
  unsigned long v32; // d1 | stack - 0x50 | stack - 0xe8
  unsigned long v33; // q1 | stack - 0x48 | stack - 0xe0
  unsigned long v34; // d0 | stack - 0x40 | stack - 0xd8
  unsigned long v35; // q0 | stack - 0x38 | stack - 0xd0
  unsigned long v36; // stack - 0x30 | stack - 0xc8 | x9
  
  v3[0] = INSTANCE;
  __RNvCs40CL2fjZNU_5delta36send_thread_request_with_diagnostics(&v2,a4,a5,a6,a1,a2,a3,v3);
  if (v2 == 0xfffffffffffffffe) {
    *(unsigned long *)&a0[8] = v4;
    *a0 = 1;
    return;
  }
  v30 = v14;
  v31 = v15;
  v32 = v16;
  v33 = v17;
  v34 = v18;
  v35 = v19;
  v36 = v20;
  v22 = v6;
  v23 = v7;
  v24 = v8;
  v25 = v9;
  v26 = v10;
  v27 = v11;
  v28 = v12;
  v29 = v13;
  memcpy(&v21,&v5,0x10);
  if (v2 != 0xffffffffffffffff) {
    v1 = v2 + 0x7ffffffffffffffa;
    if (v2 <= 0x8000000000000005)
      v1 = 5;
    if (4 <= v1) { // branch-flip
      if (v1 != 4) { // branch-flip
        if (v1 == 5)
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc14WorktreeResultECs40CL2fjZNU_5delta(&v2);
      }
      else {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc18OrganizationResultECs40CL2fjZNU_5delta((unsigned long)v3 | 8);
      }
    }
    else if (v1 != 2) { // branch-flip
      if (v1 == 3)
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc15AuthLoginResultECs40CL2fjZNU_5delta((unsigned long)v3 | 8);
    }
    else {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCslVgUnQAawMN_9delta_ipc10AuthStatusECs40CL2fjZNU_5delta((unsigned long)v3 | 8);
    }
  }
  a0[1] = 0;
  *a0 = 0;
  return;
}
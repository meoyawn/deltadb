// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100017228

void __RNCNvCs40CL2fjZNU_5delta3runs2_0B3_(char (*a0)[16],long *a1) // return-dupe x2
{
  char v1 [16]; // q0 | stack - 0x88 | stack - 0x90 | x23 | x8
  long v2; // stack - 0x90 | x8
  long v3; // stack - 0x60 | x20
  char v4 [24]; // stack - 0x78
  long *v5; // stack - 0x50 | x8
  unsigned long v6; // stack - 0x88 | x0 | x23
  long v7; // stack - 0x60 | x20
  long v8; // stack - 0x58 | x1 | x22
  unsigned long v9; // stack - 0x88 | x23
  unsigned long v10; // stack - 0x80 | x8
  long v11; // stack - 0x58 | x22
  void *v12; // stack - 0x48
  
  v8 = a1[2];
  if (v8) { // branch-flip
    v7 = a1[1];
    __RNvNtNtNtCs82bWklYMk3w_3std3sys4path4unix8absolute(&v2,v7,v8);
    if (v2 != -1) {
      *(unsigned long *)&v1[8] = v9;
      *(unsigned long *)v1 = v2;
      *a0 = *(unsigned __int128 *)v1;
      *(unsigned long *)a0[1] = v10;
      v8 = *a1;
      if (!v8)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1); // return-dupe
      return;
    }
    v6 = v9;
  }
  else {
    v6 = 0x1007602d8;
    v2 = -1;
    v9 = 0x1007602d8;
    v7 = a1[1];
  }
  v5 = &v3;
  v12 = __RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
  v3 = v7;
  v11 = v8;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v4,0x10072c889,&v5);
  v6 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core2io5error5ErrorNtB3_8StdError11ext_contextNtNtCshxvaOLs88l5_5alloc6string6StringECs40CL2fjZNU_5delta(v6,v4);
  *(unsigned long *)*a0 = 0xffffffffffffffff;
  *(unsigned long *)&(*a0)[8] = v6;
  v8 = *a1;
  if (!v8)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v8,1);
  return;
}
// Kuna v1.906 C pseudocode from Delta CLI. Not original source.
// Address: 0x100017fd4

void __RNvCs40CL2fjZNU_5delta19finish_auth_attempt(struct_2 *a0,unsigned long *a1,unsigned long a2) // return-dupe x2
{
  int v1; // w9
  unsigned long *v2; // stack - 0x58 | stack - 0xc0 | x1 | x8
  unsigned long *v3; // stack - 0x58 | x0 | x1 | x8
  unsigned long **v4; // sp | stack - 0xa0 | x0 | x8
  long v5; // stack - 0x70 | x22
  unsigned long *v6; // stack - 0xa8 | x1 | x20 | x8
  long v7; // stack - 0x50 | stack - 0x70 | stack - 0xb8 | x0 | x20 | x22 | x8
  char (*v8)[16]; // stack - 0x68 | x0 | x21
  long v9; // x0
  unsigned long *v10; // stack - 0x58 | stack - 0xc0 | x1
  long v11; // x8
  unsigned long v12; // stack - 0x60 | x0 | x23
  long v13; // stack - 0x50 | stack - 0xb8 | x0 | x8
  unsigned long v14; // stack - 0x48 | stack - 0xb0 | x9
  void *v15; // stack - 0x98
  char v16 [16]; // q0 | ram 0x10067e890 | stack - 0x90
  unsigned long **v17; // stack - 0x80 | x8
  void *v18; // stack - 0x78
  char (*v19)[16]; // stack - 0x68 | x0 | x21
  unsigned long v20; // stack - 0x60 | x23
  long v21; // stack - 0x50 | x0 | x8
  unsigned long v22; // stack - 0x48 | x9
  
  if (a2 & 1) {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,1);
    if (v21) {
      v3 = (unsigned long *)0x80;
      v22 = 0;
      v4 = &v3;
      v15 = (void *)0x10067aea8;
      memcpy(&v16,&dat_10067e890,0x10);
      v17 = (unsigned long **)((unsigned long)v17 & 0xffffffffffffff00);
      v7 = __RINvXNvCslVgUnQAawMN_9delta_ipcsZ_1__NtB5_15AuthLoginResultNtNtCslyhr8wrNgdB_10serde_core3ser9Serialize9serializeQINtNtCsiplOEWqr4uH_10serde_json3ser10SerializerQINtNtCshxvaOLs88l5_5alloc3vec3VechENtB1R_15PrettyFormatterEECs40CL2fjZNU_5delta(a1,&v4);
      if (v7) { // branch-flip
        if (v3)
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v3,1);
      }
      else {
        v7 = v21;
        if (v3 != (unsigned long *)0xffffffffffffffff) {
          v2 = v3;
          v13 = v21;
          v14 = v22;
          v15 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
          v4 = &v2;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10072bd8a,&v4);
          if (v2) {
            v7 = v13;
            v10 = v2;
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10,1); // crossjump-dupe
          }
          goto label_1000181d0;
        }
      }
      v19 = (char (*)[16])__RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsiplOEWqr4uH_10serde_json5error5ErrorE4fromCs40CL2fjZNU_5delta(v7);
      goto label_10001834c;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x80);
label_10001837c:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x13);
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x25); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  v11 = *a1 + 0x8000000000000001 & (long)*a1 >> 0x3f;
  if (2 <= v11) { // branch-flip
    if (v11 == 2) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x13,1);
      if (v8) {
        *(unsigned int *)&(*v8)[0xf] = 0xa2e6465;
        *v8 = dat_10067b6ae;
        v12 = 0x13;
        v5 = 0x13;
        v19 = v8;
        v20 = 0x13;
        v7 = 0x13;
        goto label_1000181e0;
      }
      goto label_10001837c;
    }
    if (v11 == 3) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v8 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x25,1);
      if (v8) {
        *v8 = dat_10067b6c1;
        *(unsigned long *)v8[1] = dat_10067b6d1;
        *(unsigned long *)&v8[1][8] = CONCAT35(dat_10067b6de,dat_10067b6d9);
        *(unsigned long *)&v8[1][0xd] = CONCAT53(dat_10067b6e1,dat_10067b6de);
        v12 = 0x25;
        v5 = 0x25;
        v19 = v8;
        v20 = 0x25;
        v7 = 0x25;
        goto label_1000181e0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x25);
    }
    v2 = &a1[1];
    v3 = &a1[4];
    v12 = 0x10072c0b0;
label_1000181c4:
    v4 = &v2;
    *(unsigned long *)&v16[8] = (unsigned long)__RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    *(unsigned long *)v16 = (unsigned long)&v3;
    v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,v12,&v4);
  }
  else {
    if (!v11) {
      v2 = &a1[3];
      v3 = &a1[6];
      v17 = &v6;
      v18 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      v12 = 0x10067b624;
      v6 = a1;
      goto label_1000181c4;
    }
    if (a1[4] != 0xffffffffffffffff) { // branch-flip
      v15 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCshxvaOLs88l5_5alloc6string6StringNtB6_7Display3fmtCs40CL2fjZNU_5delta;
      *(unsigned long *)&v16[8] = (unsigned long)__RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      *(unsigned long *)v16 = (unsigned long)&a1[1];
      v2 = &a1[4];
      v4 = &v2;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v3,0x10072be2e,&v4);
    }
    else {
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&v3,&a1[1]);
    }
    v4 = &v3;
    v15 = __RNvXsq_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(&v5,0x10072c09d,&v4);
    if (v3) {
      v7 = v21;
      v10 = v3;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10,1);
    }
  }
label_1000181d0:
  if (v5 != -1) {
    v8 = v19;
    v7 = v5;
    v12 = v20;
label_1000181e0:
    v4 = (unsigned long **)__RNvNtNtCs82bWklYMk3w_3std2io5stdio6stdout();
    v3 = (unsigned long *)__RNvMs9_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_6Stdout4lock(&v4);
    v9 = __RNvXsh_NtNtCs82bWklYMk3w_3std2io5stdioNtB5_10StdoutLockNtB7_5Write9write_all(&v3,v8,v12);
    if (v9) { // branch-flip
      a0->field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_2io5error5ErrorE4fromCs40CL2fjZNU_5delta(v9);
      a0->field_0x0 = 1;
      v1 = *(int *)&v3[2];
      *(int *)&v3[2] = v1 + -1;
      if (!(v1 + -1)) {
        v3[1] = 0;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v3);
      }
      if (!v7)
        return;
    }
    else {
      v1 = *(int *)&v3[2];
      *(int *)&v3[2] = v1 + -1;
      if (!(v1 + -1)) {
        v3[1] = 0;
        __RNvMNtNtNtNtNtCs82bWklYMk3w_3std3sys3pal4unix4sync5mutexNtB2_5Mutex6unlock(*v3);
      }
      a0->field_0x1 = 0x8000000000000000 < *a1;
      a0->field_0x0 = 0;
      if (!v7)
        return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7,1);
    return;
  }
label_10001834c:
  a0->field_0x8 = (unsigned long)v19;
  a0->field_0x0 = 1;
  return;
}
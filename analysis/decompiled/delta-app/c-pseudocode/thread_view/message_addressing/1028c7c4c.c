// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::message_addressing::truncate_start
// Address: 0x1028c7c4c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8IpwkmZUuEM_11thread_view18message_addressing14truncate_start(unsigned long *a0,unsigned char *a1,unsigned char *a2,long a3)
{
  long v1; // x14
  unsigned char v2; // w12 | w13
  unsigned char *v3; // stack - 0x60 | x0 | x11 | x12
  char *v4; // sp | stack - 0x50 | x9
  void *v5; // x0 | x20
  unsigned long *v6; // x8
  unsigned long *v7; // x8
  unsigned char *v8; // stack - 0x60 | x0 | x11 | x12 | x13 | x14
  unsigned char *v9; // stack - 0x60 | x0 | x11 | x12 | x13 | x14
  unsigned long v10; // x22
  unsigned char *v11; // stack - 0x58 | x3
  void *v12; // stack - 0x48
  
  v4 = &v3;
  v11 = NULL;
  if (a3) { // branch-flip
    v8 = a1;
    do {
      if (v8 == &a1[(long)a2]) goto label_1028c7d04;
      v9 = &v8[1];
      v2 = *v8;
      if ((char)v2 <= '\xff') {
        v1 = 3;
        if (0xf0 <= v2)
          v1 = 4;
        v9 = &v8[2];
        if (0xe0 <= v2)
          v9 = &v8[v1];
      }
      v11 = &v9[v11 - v8];
      a3 -= 1;
      v8 = v9;
    } while (a3);
  }
  else {
    v9 = a1;
  }
  if (v9 != &a1[(long)a2]) {
    if (!v11) {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view; // return-dupe
      v3 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10935a952,&v4);
      return;
    }
    if (a2 <= v11) { // branch-flip
      if (v11 == a2) {
        v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
        v3 = a1;
        __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10935a952,&v4);
        return;
      }
    }
    else if ('\xbf' < (char)a1[(long)v11]) {
      v12 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs8IpwkmZUuEM_11thread_view;
      v3 = a1;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x10935a952,&v4);
      return;
    }
    a1 = (unsigned char *)__RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(a1,a2,0,v11,0x1096497e8);
    a0 = v6;
  }
label_1028c7d04:
  if (0 <= (long)a2) goto label_1028c7d18;
  v10 = 0;
  while( true ) {
    a1 = (unsigned char *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a2);
    a0 = v7;
label_1028c7d18:
    if (!a2) break;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 1;
    v5 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
    if (v5) {
      memcpy(v5,a1,(unsigned long)a2);
label_1028c7d98:
      *a0 = (unsigned long)a2;
      a0[1] = (unsigned long)v5;
      a0[2] = (unsigned long)a2;
      return;
    }
  }
  v5 = (void *)0x1;
  goto label_1028c7d98;
}

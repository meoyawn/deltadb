// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::session::Sessions<acp_client::agent_connections::ForegroundWork>>::live
// Address: 0x10200c874; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE4liveCskBvt0J3yUNa_11acp_harness(unsigned long *a0,void *a1,void *a2,unsigned long a3)
{
  char v1; // w8 | w9
  long v2; // x28 | x8
  long v3; // x20 | x24 | x8
  unsigned long v4; // x19 | x2 | x8
  unsigned long v5; // x8
  int v6; // w0
  void *v7; // x0 | x22
  long v8; // x28 | x8
  long v9; // x22
  long v10; // x23
  unsigned long v11; // x23 | x8
  long v12; // x24
  unsigned long v13; // x25
  unsigned long v14; // x25 | x26
  long v15; // x27
  
  if (((unsigned char *)a1)[0x4b0] & 1) {
    *a0 = 1;
    return;
  }
  if (((long *)a1)[8] == -1) {
    *a0 = 0;
    return;
  }
  v9 = ((long *)a1)[0x93];
  if (v9) {
    v10 = ((long *)a1)[0x94];
    while( true ) {
      v14 = *(unsigned short *)(v9 + 0x42a);
      v15 = v14 * 0x18;
      v13 = 0xffffffffffffffff;
      v8 = v9 + 8;
      v3 = v9 + 200;
      do {
        v12 = v3;
        if (!v15) goto label_10200c940;
        v2 = v8 + 0x18;
        v5 = *(unsigned long *)(v8 + 0x10);
        v4 = a3;
        if (v5 <= a3)
          v4 = v5;
        v6 = memcmp(a2,*(void **)(v8 + 8),v4);
        v3 = a3 - v5;
        if (v6)
          v3 = v6;
        v1 = 0 < v3;
        if (v3 <= -1)
          v1 = '\xff';
        v3 = v12 + 0x48;
        v13 += 1;
        v15 -= 0x18;
        v8 = v2;
      } while (v1 == '\x01');
      v14 = v13;
      if (!v1) {
        if (*(char *)(v12 + 0x88) == '\x02') {
          *a0 = 0xffffffffffffffff;
          a0[1] = v3;
          return;
        }
        if (0 <= (long)a3) goto label_10200c9c0;
        goto label_10200c9b0;
      }
label_10200c940:
      if (!v10) break;
      v9 = *(long *)(v9 + v14 * 8 + 0x430);
      v10 -= 1;
    }
  }
  if (0 <= (long)a3) { // branch-flip
    if (a3) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1);
      if (!v7) goto label_10200c9b4;
      memcpy(v7,a2,a3);
    }
    else {
      v7 = (void *)0x1;
    }
    v11 = 3;
  }
  else {
label_10200c9b0:
    v11 = 0;
label_10200c9b4:
    do {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,a3);
label_10200c9c0:
      if (!a3) {
        v7 = (void *)0x1;
        goto label_10200ca00;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1);
    } while (!v7);
    memcpy(v7,a2,a3);
label_10200ca00:
    v11 = 4;
  }
  *a0 = v11;
  a0[1] = a3;
  a0[2] = (unsigned long)v7;
  a0[3] = a3;
  return;
}

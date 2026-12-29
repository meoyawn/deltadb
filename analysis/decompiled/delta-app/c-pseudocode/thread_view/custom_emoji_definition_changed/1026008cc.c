// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::custom_emoji_definition_changed
// Address: 0x1026008cc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed(char (*a0)[16])
{
  unsigned long v1; // d0 | stack - 0x70 | x8
  char v2 [16]; // q0 | stack - 0x50 | x21 | x8
  long v3; // tmp_ldxn | x8
  unsigned long v4; // x0 | x20
  undefined8 v5; // stack - 0x48 | x1 | x21
  char (*v6)[16]; // x0 | x19 | x8 | x9
  unsigned long *v7; // sp | x8
  unsigned long v8; // x22
  long *v9; // q0 | stack - 0x68 | x8
  unsigned long v10; // stack - 0x60 | x8
  unsigned long v11; // stack - 0x40 | x1 | x8
  
  v7 = &v1;
  v8 = *(unsigned long *)*a0;
  v3 = 3;
  if (3 <= v8)
    v3 = v8 - 3;
  if (2 <= v3) { // branch-flip
    if (v3 != 2) {
      v6 = a0;
      goto label_102600954;
    }
    v1 = ((unsigned long *)*a0)[1];
    v9 = *(long **)a0[1];
    v4 = *(unsigned long *)a0[1];
    v10 = *(unsigned long *)&a0[1][8];
    *(unsigned __int128 *)v2 = a0[2];
    v11 = *(unsigned long *)a0[3];
    v5 = *(unsigned long *)&a0[1][8];
    if (__RNCNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed0B3_(v4,v5) & 1) // branch-flip
      v4 = 1;
    else {
      v4 = __RNCNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed0B3_(*(unsigned long *)&a0[2][8],*(unsigned long *)a0[3]);
    }
    v3 = *(long *)*(unsigned long *)&v2[8];
    *(long *)*(unsigned long *)&v2[8] = v3 + -1;
    LORelease();
    if (v3 == 1) {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((unsigned long)v2 | 8);
    }
    v3 = *v9;
    *v9 = v3 + -1;
    LORelease();
    if (v3 != 1) goto label_1026009f8;
  }
  else {
    v6 = (char (*)[16])((long)*a0 + 8);
label_102600954:
    *(unsigned __int128 *)v2 = *v6;
    v11 = *(unsigned long *)v6[1];
    v5 = *(unsigned long *)&v2[8];
    v4 = __RNCNvCs8IpwkmZUuEM_11thread_view31custom_emoji_definition_changed0B3_(*(unsigned long *)&v2[8],v11);
    v3 = *(long *)v5;
    *(long *)v5 = v3 + -1;
    LORelease();
    if (v3 != 1) goto label_1026009f8;
    v7 = (char *)v2;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbDOmPPY3Dh7_4path8rel_path7RelPathE9drop_slowBK_((unsigned long)v7 | 8);
label_1026009f8:
  if (v8 <= 2) {
    if ((a0[1][8]) && (2 <= *(unsigned long *)a0[4]))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a0[2],*(unsigned long *)a0[4] << 5,8);
    if ((a0[4][8]) && (2 <= *(unsigned long *)a0[7]))
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(unsigned long *)a0[5],*(unsigned long *)a0[7] << 5,8);
  }
  return v4;
}

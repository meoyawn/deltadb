// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::thread_upload_status
// Address: 0x100c62edc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCs8hsSsqM5tuH_9delta_app20thread_upload_status(char a0[16],long *a1,unsigned long *a2) // ternary
{
  long v1; // stack - 0x68 | x19
  unsigned long v2; // stack - 0x60 | x20
  long v3; // stack - 0x68 | x19
  long *v4; // stack - 0x50 | x8
  char v5; // stack - 0x31
  unsigned long v6; // x8
  long v7; // x21 | x9
  unsigned long v8; // stack - 0x60 | x20
  unsigned long v9; // stack - 0x58
  unsigned long v10; // stack - 0x48
  unsigned long v11; // stack - 0x40
  
  v7 = *a2 - 10;
  if (*a2 <= 9)
    v7 = 7;
  if (4 < v7) {
    if (v7 == 5) {
      v6 = a2[1];
      if (v6 != 0xffffffffffffffff) {
        v7 = v6 - 2;
        if (v6 <= 1)
          v7 = 3;
        if (3 <= v7) { // branch-flip
          if (5 <= v7) { // branch-flip
            v6 = (v7 != 5) ? 8 : 7; // branch-flip
          }
          else {
            *(unsigned __int128 *)a0 = *(char (*)[16])&a2[2];
          }
        }
        else if (v7) // branch-flip
          *(unsigned __int128 *)a0 = *(char (*)[16])&a2[2];
        else {
          v6 = 2;
        }
      }
      *a1 = 5;
      a1[1] = v6;
      *(char (*)[16])&a1[2] = *(unsigned __int128 *)a0;
      return;
    }
    if (v7 != 6) {
      v3 = 0;
      v8 = 1;
      v11 = 0x60000020;
      v4 = &v3;
      v9 = 0;
      v10 = 0x1095538a8;
      if (__RNvXNtCs8hsSsqM5tuH_9delta_app13thread_uploadNtB2_17ThreadUploadErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(a2,&v4))
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10780bc14,0x37,&v5,0x1095517e8,0x1095538d8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      v2 = v8;
      v1 = v3;
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&a1[1],v8,v9);
      if (v1) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
        *a1 = v7;
        return;
      }
    }
  }
  *a1 = v7;
  return;
}

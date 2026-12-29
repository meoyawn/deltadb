// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::git_attributes::AttributeIndex>::conversion
// Address: 0x105e2b7d4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs2_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14AttributeIndex10conversion(void *a0) // early-return
{
  long v1; // x8
  unsigned long v2; // x27
  unsigned long v3; // tmp
  void *v4; // stack - 0xa0 | x22
  long v5; // stack - 0x90 | stack - 0xa8 | x19 | x8
  void *v6; // stack - 0xa0 | x22
  void *v7 [2]; // stack - 0x88
  unsigned long v8; // x0 | x28
  void *v9; // x1
  unsigned char v10; // b8 | d8 | h8 | s8 | w8
  void **v11; // x8
  long v12; // x24
  unsigned long v13; // x25
  long v14; // x26
  unsigned long v15; // d9 | x0 | x20
  unsigned long v16; // stack - 0x98 | x21
  long v17; // stack - 0x90 | x19 | x8
  unsigned char v18; // stack - 0x78 | w8
  
  __RNvMs2_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14AttributeIndex10attributes(&v5);
  if ((v5 != -1) && (((long *)a0)[0x6e])) {
    v8 = __RINvYNtNtNtCs82bWklYMk3w_3std4hash6random11RandomStateNtNtCs8Mbv00yxnRz_4core4hash11BuildHasher8hash_oneRNtNtCshxvaOLs88l5_5alloc6string6StringECs3D23YHuNlAj_7deltadb((long)a0 + 0x378,&v5);
    v4 = v6;
    v12 = 0;
    v13 = ((unsigned long *)a0)[0x6c];
    v14 = ((long *)a0)[0x6b];
    v10 = v8 >> 0x39;
    v8 &= v13;
    v15 = *(unsigned long *)(v14 + v8);
    v2 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v10),-((unsigned char)v15 == v10)))))))) & 0x8080808080808080;
label_105e2b85c:
    if (!v2) {
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v15 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v15 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v15 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v15 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v15 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v15 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v15 >> 8) == '\xff'),-((char)v15 == '\xff')))))))),1) & 1) goto label_105e2b8e0;
      v12 += 8;
      v8 = v8 + v12 & v13;
      v15 = *(unsigned long *)(v14 + v8);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v15 >> 0x38) == v10),CONCAT16(-((unsigned char)((unsigned long)v15 >> 0x30) == v10),CONCAT15(-((unsigned char)((unsigned long)v15 >> 0x28) == v10),CONCAT14(-((unsigned char)((unsigned long)v15 >> 0x20) == v10),CONCAT13(-((unsigned char)((unsigned long)v15 >> 0x18) == v10),CONCAT12(-((unsigned char)((unsigned long)v15 >> 0x10) == v10),CONCAT11(-((unsigned char)((unsigned long)v15 >> 8) == v10),-((unsigned char)v15 == v10)))))))) & 0x8080808080808080;
      goto label_105e2b85c;
    }
    v3 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
    v1 = v14 + (v8 + ((unsigned long)LZCOUNT(v3 >> 0x20 | v3 << 0x20) >> 3) & v13) * -0x18;
    if ((v16 != *(unsigned long *)(v1 + -8)) || (v9 = *(void **)(v1 + -0x10), memcmp(v4,v9,v16))) {
      v2 = v2 - 1 & v2;
      goto label_105e2b85c;
    }
  }
  else {
label_105e2b8e0:
    if ((v17 == -1) && (!(v18 & 1))) {
      v15 = __RNvMs1_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14PathAttributes15conversion_mode(&v5,(unsigned char)((char *)a0)[0x38a],(unsigned char)((char *)a0)[0x389]);
      if (0xfffffffffffffffd < (unsigned long)(v5 - 1U))
        return v15;
      v11 = &v6;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v11,v5,1); // return-dupe
      return v15;
    }
  }
  if (v5 != -1 && v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v5,1);
  v5 = v17;
  if (0xfffffffffffffffe <= (unsigned long)(v5 - 1U))
    return 0xff;
  v15 = 0xff;
  v11 = v7;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v11,v5,1);
  return v15;
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::rope::Rope<delta_collections::allocator::ArcAllocator>>::last_newline_offset
// Address: 0x1052036bc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19last_newline_offsetCsd3o7nXBhynO_6thread(long *a0,unsigned long a1,unsigned long a2) // early-return, return-dupe
{
  long v1; // x1 | x23
  char *v2; // x9
  unsigned long v3; // x1 | x20 | x22
  unsigned long v4; // x1 | x20 | x21 | x22
  unsigned long v5; // x11 | x8
  unsigned long v6; // x10 | x11 | x8
  unsigned long v7; // x12
  unsigned int v8; // w8
  unsigned short v9; // q0
  unsigned short v10; // q0
  unsigned short v11; // q0
  char v12 [8]; // q0 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | x8 | x9
  long v13; // stack - 0x58 | x8
  char v14 [16]; // q0 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x200 | w8
  long v15; // x1 | x23
  undefined8 v16; // stack - 0x200 | x8
  long *v17; // stack - 0x1f8 | x10 | x8 | x9
  unsigned long v18; // x10 | x13
  unsigned long v19; // x10 | x12
  char *v20; // x10 | x12
  char *v21; // x10 | x12
  long v22; // x12 | x22
  unsigned long v23; // x19
  unsigned short v24; // h0
  unsigned int v25; // s0
  undefined6 v26; // d0
  char v27 [16]; // d0 | q0
  char v28 [16]; // d0 | q0
  char v29 [16]; // d0 | q0
  char v30 [16]; // b4 | d4 | h4 | q4 | s4
  long *v31; // stack - 0x1f8 | x10 | x8
  char v32 [16]; // q0 | stack - 0x1e0 | stack - 0x1f0 | stack - 0x200
  unsigned int v33; // stack - 0x1d0
  
  v8 = *(unsigned int *)(*a0 + 0x20);
  v33 = 0;
  *(unsigned __int128 *)v12 = ZEXT816(0);
  memcpy(&v14,&v12,0x10); // branch-flip
  memcpy(&v32,&v12,0x10);
  if (v8) {
    v22 = v8 * 0x38UL;
    v15 = *a0 + 0x28;
    do {
      v1 = v15 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v12,v15,1);
      v22 -= 0x38;
      v15 = v1;
    } while (v22);
    v16 = *(unsigned long *)v12;
  }
  else {
    v16 = 0;
  }
  v3 = (unsigned long)v16;
  if (a1 <= (unsigned long)v16)
    v3 = a1;
  if (a2 <= (unsigned long)v16)
    v16 = (char[8])a2;
  v4 = (unsigned long)v16;
  if ((unsigned long)v16 <= v3)
    v4 = v3;
  if ((unsigned long)v16 <= a1)
    return 0;
  v17 = (long *)a0[4];
  if (a0[1]) { // branch-flip
    if (v17)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    *(unsigned long *)v12 = 0;
    v17 = &a0[1];
  }
  else {
    *(unsigned long *)v12 = 1;
    if (!v17)
      *(unsigned long *)v12 = 2;
  }
  *(unsigned int *)&v14[8] = 0;
  *(unsigned long *)v14 = (unsigned long)a0;
  v31 = v17;
  v13 = v4 - 1;
  __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECsd3o7nXBhynO_6thread(v12,&v13,1);
  while( true ) {
    if (!*(unsigned int *)&v14[8])
      return 0;
    v17 = *(long **)&v14[(unsigned int)*(unsigned int *)&v14[8] * 0x18UL + -8];
    if (*v17 != 1)
      return 0;
    v18 = *(unsigned long *)&v14[(unsigned int)*(unsigned int *)&v14[8] * 0x18UL];
    if (*(unsigned int *)&v17[0xe3] <= v18)
      return 0;
    v23 = *(unsigned long *)&v14[(unsigned int)*(unsigned int *)&v14[8] * 0x18UL + 8];
    v19 = *(unsigned int *)((long)v17 + v18 * 0x84 + 0x71c);
    if (v23 + v19 <= v3) break;
    v5 = 0;
    if (v23 <= v3)
      v5 = v3 - v23;
    v6 = v19;
    if (v5 <= v19)
      v6 = v5;
    v7 = 0;
    if (v23 <= v4)
      v7 = v4 - v23;
    if (v7 <= v19)
      v19 = v7;
    if (v5 < v19) {
      v22 = v18 * 0x84 + 0x720;
      v2 = &((char *)v17)[v6 + v22];
      v20 = &((char *)v17)[v19 + v22];
      v18 = v19 - v6;
      if (0x10 <= v18) { // branch-flip
        v24 = CONCAT11(-(v20[-0xf] == '\n'),-(v20[-0x10] == '\n'));
        v25 = CONCAT13(-(v20[-0xd] == '\n'),CONCAT12(-(v20[-0xe] == '\n'),v24));
        v26 = CONCAT15(-(v20[-0xb] == '\n'),CONCAT14(-(v20[-0xc] == '\n'),v25));
        *(unsigned long *)v27 = CONCAT17(-(v20[-9] == '\n'),CONCAT16(-(v20[-10] == '\n'),v26));
        v27[8] = -(v20[-8] == '\n');
        v27[9] = -(v20[-7] == '\n');
        v27[10] = -(v20[-6] == '\n');
        v27[0xb] = -(v20[-5] == '\n');
        v27[0xc] = -(v20[-4] == '\n');
        v27[0xd] = -(v20[-3] == '\n');
        v27[0xe] = -(v20[-2] == '\n');
        v27[0xf] = -(v20[-1] == '\n');
        v11 = CONCAT11(v27[9],v27[8]);
        v10 = CONCAT11(v27[0xb],v27[10]);
        v9 = CONCAT11(v27[0xd],v27[0xc]);
        if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v27,0xe) >> 4),CONCAT16((char)(v9 >> 4),CONCAT15((char)(v10 >> 4),CONCAT14((char)(v11 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v27 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v26 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v25 >> 0x14),(char)(v24 >> 4)))))))) & 0x8888888888888888)
          return 1;
        v21 = (char *)((unsigned long)v20 & 0xfffffffffffffff0);
        v22 = v19 - ((unsigned long)v20 & 0xf);
        v20 = v21;
        if ((v18 <= 0x3f || (long)(v22 - (v6 + 0x40)) < 0) == (v18 > 0x3f && SBORROW8(v22,v6 + 0x40))) {
          do {
            v21 = &v20[-0x40];
            v30[0] = -(v20[-0x30] == '\n') | -(*v21 == '\n') | -(v20[-0x20] == '\n') | -(v20[-0x10] == '\n');
            v30[1] = -(v20[-0x2f] == '\n') | -(v20[-0x3f] == '\n') | -(v20[-0x1f] == '\n') | -(v20[-0xf] == '\n');
            v30[2] = -(v20[-0x2e] == '\n') | -(v20[-0x3e] == '\n') | -(v20[-0x1e] == '\n') | -(v20[-0xe] == '\n');
            v30[3] = -(v20[-0x2d] == '\n') | -(v20[-0x3d] == '\n') | -(v20[-0x1d] == '\n') | -(v20[-0xd] == '\n');
            v30[4] = -(v20[-0x2c] == '\n') | -(v20[-0x3c] == '\n') | -(v20[-0x1c] == '\n') | -(v20[-0xc] == '\n');
            v30[5] = -(v20[-0x2b] == '\n') | -(v20[-0x3b] == '\n') | -(v20[-0x1b] == '\n') | -(v20[-0xb] == '\n');
            v30[6] = -(v20[-0x2a] == '\n') | -(v20[-0x3a] == '\n') | -(v20[-0x1a] == '\n') | -(v20[-10] == '\n');
            v30[7] = -(v20[-0x29] == '\n') | -(v20[-0x39] == '\n') | -(v20[-0x19] == '\n') | -(v20[-9] == '\n');
            v30[8] = -(v20[-0x28] == '\n') | -(v20[-0x38] == '\n') | -(v20[-0x18] == '\n') | -(v20[-8] == '\n');
            v30[9] = -(v20[-0x27] == '\n') | -(v20[-0x37] == '\n') | -(v20[-0x17] == '\n') | -(v20[-7] == '\n');
            v30[10] = -(v20[-0x26] == '\n') | -(v20[-0x36] == '\n') | -(v20[-0x16] == '\n') | -(v20[-6] == '\n');
            v30[0xb] = -(v20[-0x25] == '\n') | -(v20[-0x35] == '\n') | -(v20[-0x15] == '\n') | -(v20[-5] == '\n');
            v30[0xc] = -(v20[-0x24] == '\n') | -(v20[-0x34] == '\n') | -(v20[-0x14] == '\n') | -(v20[-4] == '\n');
            v30[0xd] = -(v20[-0x23] == '\n') | -(v20[-0x33] == '\n') | -(v20[-0x13] == '\n') | -(v20[-3] == '\n');
            v30[0xe] = -(v20[-0x22] == '\n') | -(v20[-0x32] == '\n') | -(v20[-0x12] == '\n') | -(v20[-2] == '\n');
            v30[0xf] = -(v20[-0x21] == '\n') | -(v20[-0x31] == '\n') | -(v20[-0x11] == '\n') | -(v20[-1] == '\n');
            if (SUB168(NEON_umaxp(*(unsigned __int128 *)v30,*(unsigned __int128 *)v30,1),0))
              return 1;
            v20 = v21;
          } while (&v2[0x40] <= v21);
        }
        while (&v2[0x10] <= v21) {
          v24 = CONCAT11(-(v21[-0xf] == '\n'),-(v21[-0x10] == '\n'));
          v25 = CONCAT13(-(v21[-0xd] == '\n'),CONCAT12(-(v21[-0xe] == '\n'),v24));
          v26 = CONCAT15(-(v21[-0xb] == '\n'),CONCAT14(-(v21[-0xc] == '\n'),v25));
          *(unsigned long *)v28 = CONCAT17(-(v21[-9] == '\n'),CONCAT16(-(v21[-10] == '\n'),v26));
          v28[8] = -(v21[-8] == '\n');
          v28[9] = -(v21[-7] == '\n');
          v28[10] = -(v21[-6] == '\n');
          v28[0xb] = -(v21[-5] == '\n');
          v28[0xc] = -(v21[-4] == '\n');
          v28[0xd] = -(v21[-3] == '\n');
          v28[0xe] = -(v21[-2] == '\n');
          v28[0xf] = -(v21[-1] == '\n');
          v11 = CONCAT11(v28[9],v28[8]);
          v10 = CONCAT11(v28[0xb],v28[10]);
          v9 = CONCAT11(v28[0xd],v28[0xc]);
          v21 = &v21[-0x10];
          if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v28,0xe) >> 4),CONCAT16((char)(v9 >> 4),CONCAT15((char)(v10 >> 4),CONCAT14((char)(v11 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v28 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v26 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v25 >> 0x14),(char)(v24 >> 4)))))))) & 0x8888888888888888)
            return 1;
        }
        if (v2 < v21) {
          v24 = CONCAT11(-(v2[1] == '\n'),-(*v2 == '\n'));
          v25 = CONCAT13(-(v2[3] == '\n'),CONCAT12(-(v2[2] == '\n'),v24));
          v26 = CONCAT15(-(v2[5] == '\n'),CONCAT14(-(v2[4] == '\n'),v25));
          *(unsigned long *)v29 = CONCAT17(-(v2[7] == '\n'),CONCAT16(-(v2[6] == '\n'),v26));
          v29[8] = -(v2[8] == '\n');
          v29[9] = -(v2[9] == '\n');
          v29[10] = -(v2[10] == '\n');
          v29[0xb] = -(v2[0xb] == '\n');
          v29[0xc] = -(v2[0xc] == '\n');
          v29[0xd] = -(v2[0xd] == '\n');
          v29[0xe] = -(v2[0xe] == '\n');
          v29[0xf] = -(v2[0xf] == '\n');
          v11 = CONCAT11(v29[9],v29[8]);
          v10 = CONCAT11(v29[0xb],v29[10]);
          v9 = CONCAT11(v29[0xd],v29[0xc]);
          if (CONCAT17((char)(SUB162(*(unsigned __int128 *)v29,0xe) >> 4),CONCAT16((char)(v9 >> 4),CONCAT15((char)(v10 >> 4),CONCAT14((char)(v11 >> 4),CONCAT13((char)(unsigned short)((unsigned long)*(unsigned long *)v29 >> 0x34),CONCAT12((char)(unsigned short)((undefined6)v26 >> 0x24),CONCAT11((char)(unsigned short)((unsigned int)v25 >> 0x14),(char)(v24 >> 4)))))))) & 0x8888888888888888)
            return 1;
        }
      }
      else {
        while (v2 < v20) {
          v20 = &v20[-1];
          if (*v20 == '\n')
            return 1;
        }
      }
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB7_9allocator12ArcAllocatorE4prevCsd3o7nXBhynO_6thread(v12);
    if (!v23)
      return 0;
  }
  return 0;
}

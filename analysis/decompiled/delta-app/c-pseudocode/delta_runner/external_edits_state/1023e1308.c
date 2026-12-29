// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::external_edits_state::ExternalEditsState>::fallback_version
// Address: 0x1023e1308; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvMNtCs9gzNNEMJy83_12delta_runner20external_edits_stateNtB2_18ExternalEditsState16fallback_version(void *a0,struct_72 *a1,struct_73 *a2,struct_73 *a3)
{
  long v1; // x8
  unsigned long v2; // x16
  unsigned long v3; // x10
  long v4; // x13
  unsigned long v5; // x12
  unsigned long v6; // tmp
  unsigned long v7; // x15 | x8
  long v8; // x8 | x9
  unsigned char v9; // b0 | d0 | h0 | s0 | w14
  unsigned long v10; // d2
  
  if (!((long *)a0)[7])
    return 0;
  v8 = 0;
  v3 = a1->field_0x0;
  v7 = (a1->field_0x8 ^ ((unsigned long)(v3 * 0x517cc1b727220a95) >> 0x3b | v3 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v4 = ((long *)a0)[4];
  v5 = ((unsigned long *)a0)[5];
  v9 = v7 >> 0x39;
  v7 &= v5;
  v10 = *(unsigned long *)(v4 + v7);
  v2 = CONCAT17(-((unsigned char)((unsigned long)v10 >> 0x38) == v9),CONCAT16(-((unsigned char)((unsigned long)v10 >> 0x30) == v9),CONCAT15(-((unsigned char)((unsigned long)v10 >> 0x28) == v9),CONCAT14(-((unsigned char)((unsigned long)v10 >> 0x20) == v9),CONCAT13(-((unsigned char)((unsigned long)v10 >> 0x18) == v9),CONCAT12(-((unsigned char)((unsigned long)v10 >> 0x10) == v9),CONCAT11(-((unsigned char)((unsigned long)v10 >> 8) == v9),-((unsigned char)v10 == v9)))))))) & 0x8080808080808080;
  while( true ) {
    if (!v2) {
      if (NEON_umaxv(CONCAT17(-((char)((unsigned long)v10 >> 0x38) == '\xff'),CONCAT16(-((char)((unsigned long)v10 >> 0x30) == '\xff'),CONCAT15(-((char)((unsigned long)v10 >> 0x28) == '\xff'),CONCAT14(-((char)((unsigned long)v10 >> 0x20) == '\xff'),CONCAT13(-((char)((unsigned long)v10 >> 0x18) == '\xff'),CONCAT12(-((char)((unsigned long)v10 >> 0x10) == '\xff'),CONCAT11(-((char)((unsigned long)v10 >> 8) == '\xff'),-((char)v10 == '\xff')))))))),1) & 1)
        return 0;
      v8 += 8;
      v7 = v7 + v8 & v5;
      v10 = *(unsigned long *)(v4 + v7);
      v2 = CONCAT17(-((unsigned char)((unsigned long)v10 >> 0x38) == v9),CONCAT16(-((unsigned char)((unsigned long)v10 >> 0x30) == v9),CONCAT15(-((unsigned char)((unsigned long)v10 >> 0x28) == v9),CONCAT14(-((unsigned char)((unsigned long)v10 >> 0x20) == v9),CONCAT13(-((unsigned char)((unsigned long)v10 >> 0x18) == v9),CONCAT12(-((unsigned char)((unsigned long)v10 >> 0x10) == v9),CONCAT11(-((unsigned char)((unsigned long)v10 >> 8) == v9),-((unsigned char)v10 == v9)))))))) & 0x8080808080808080;
      continue;
    }
    v6 = (v2 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v2 >> 7 & 0xff00ff00ff00ff) << 8;
    v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
    v1 = v4 + (v7 + ((unsigned long)LZCOUNT(v6 >> 0x20 | v6 << 0x20) >> 3) & v5) * -0x78;
    if (a1->field_0x8 == *(unsigned long *)(v1 + -0x70) && v3 == *(long *)(v1 + -0x78)) {
      if (*(long *)(v1 + -0x68) != a2->field_0x0)
        return 0;
      if (*(char *)(v1 + -0x60) != a2->field_0x8)
        return 0;
      if (*(char *)(v1 + -0x60)) { // branch-flip
        if (*(long *)(v1 + -0x57) != *(long *)((long)&a2[1].field_0x0 + 1) || *(long *)(v1 + -0x5f) != *(long *)a2->field_0x9)
          return 0;
      }
      else if ((*(long *)(v1 + -0x5f) != *(long *)a2->field_0x9 || *(long *)(v1 + -0x57) != *(long *)((long)&a2[1].field_0x0 + 1)) || *(int *)(v1 + -0x4f) != *(int *)a2[1].field_0x9)
        return 0;
      if (*(long *)(v1 + -0x48) != a3->field_0x0)
        return 0;
      if (*(char *)(v1 + -0x40) != a3->field_0x8)
        return 0;
      if (*(char *)(v1 + -0x40)) {
        v8 = v1 + -0x28;
        if (*(long *)(v1 + -0x3f) != *(long *)a3->field_0x9 || *(long *)(v1 + -0x37) != *(long *)((long)&a3[1].field_0x0 + 1))
          v8 = 0;
        return v8;
      }
      v8 = v1 + -0x28;
      if ((*(long *)(v1 + -0x3f) != *(long *)a3->field_0x9 || *(long *)(v1 + -0x37) != *(long *)((long)&a3[1].field_0x0 + 1)) || *(int *)(v1 + -0x2f) != *(int *)a3[1].field_0x9)
        v8 = 0;
      return v8;
    }
    v2 = v2 - 1 & v2;
  }
}

// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent::image_count_in_request
// Address: 0x1035615f8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long __RNvCsdNV5Aq88hmr_5agent22image_count_in_request(void *a0) // early-return
{
  undefined6 v1; // d29 | d5 | tmpd1
  undefined6 v2; // d0 | d8 | tmpd1
  undefined3 v3; // s0 | s11
  undefined6 v4; // d12 | tmpd1
  undefined6 v5; // d11 | tmpd1
  undefined6 v6; // d15 | tmpd1
  long v7; // x0
  long v8; // x1
  long v9; // x2
  long v10; // q2 | x3 | x6
  unsigned long *v11; // x4
  char *v12; // x4 | x7
  char *v13; // tmp_ldxn | x4 | x7
  unsigned long v14; // x3 | x5
  unsigned long v15; // x5
  long v16; // d0 | d1 | d2 | x7
  long v17; // x10
  long v18; // x17
  unsigned long v19; // x19 | x5 | x8
  long v20; // d3 | q1
  long v21; // d2 | q3
  long v22; // d4 | q2
  long v23; // d3 | q4
  long v24; // d5 | q3
  long v25; // d4 | q5
  long v26; // d6 | q4
  long v27; // q6
  long v28; // d7
  long v29; // q7
  long v30; // d16
  long v31; // q16
  long v32; // d17
  long v33; // q17
  long v34; // d18
  long v35; // q18
  long v36; // d19
  long v37; // q19
  long v38; // d20
  long v39; // q20
  long v40; // d21
  long v41; // q21
  long v42; // d22
  long v43; // q22
  long v44; // d23
  long v45; // q23
  long v46; // d24
  long v47; // q24
  long v48; // d25 | stack - 0xb0
  long v49; // q25 | stack - 0xa8
  
  if (!((long *)a0)[6])
    return 0;
  v17 = 0;
  v7 = 0;
  while( true ) {
    v9 = ((long *)a0)[5] + v17 * 0x28;
    v18 = *(long *)(v9 + 0x10);
    if (v18) {
      v8 = 0;
      do {
        v11 = (unsigned long *)(*(long *)(v9 + 8) + v8 * 0xa0);
        v14 = *v11 ^ 0x8000000000000000;
        if (0 <= (long)*v11)
          v14 = 4;
        v16 = 0;
        if (!(1L << (v14 & 0x3f) & 0x57U)) {
          if (v14 != 3) { // branch-flip
            v14 = v11[3];
            if (v14) { // branch-flip
              v12 = (char *)v11[2];
              if (8 <= v14) { // branch-flip
                if (0x20 <= v14) { // branch-flip
                  v48 = 0;
                  v49 = 0;
                  v16 = 0;
                  v10 = 0;
                  v15 = v14 & 0xffffffffffffffe0;
                  v20 = 0;
                  v21 = 0;
                  v22 = 0;
                  v23 = 0;
                  v19 = v14 & 0xffffffffffffffe0;
                  v32 = 0;
                  v33 = 0;
                  v24 = 0;
                  v25 = 0;
                  v28 = 0;
                  v29 = 0;
                  v26 = 0;
                  v27 = 0;
                  v36 = 0;
                  v37 = 0;
                  v30 = 0;
                  v31 = 0;
                  v38 = 0;
                  v39 = 0;
                  v44 = 0;
                  v45 = 0;
                  v34 = 0;
                  v35 = 0;
                  v42 = 0;
                  v43 = 0;
                  v40 = 0;
                  v41 = 0;
                  v46 = 0;
                  v47 = 0;
                  v13 = v12;
                  do {
                    v1 = (undefined6)CONCAT14(~-(v13[0x18] == '\xff'),(unsigned int)CONCAT12(~-(v13[0x18] == '\xff'),(unsigned short)(unsigned char)~-(*v13 == '\xff'))) & 0xffff0000ffff;
                    v2 = (undefined6)CONCAT14(~-(v13[0xd8] == '\xff'),(unsigned int)CONCAT12(~-(v13[0xd8] == '\xff'),(unsigned short)(unsigned char)~-(v13[0xc0] == '\xff'))) & 0xffff0000ffff;
                    v3 = CONCAT12(~-(v13[0x198] == '\xff'),CONCAT11(~-(v13[0x198] == '\xff'),~-(v13[0x180] == '\xff'))) & 0xff00ff;
                    v4 = (undefined6)CONCAT14((char)(v3 >> 0x10),(unsigned int)v3) & 0xffff0000ffff;
                    v5 = (undefined6)CONCAT14(~-(v13[0x1f8] == '\xff'),(unsigned int)CONCAT12(~-(v13[0x1f8] == '\xff'),(unsigned short)(unsigned char)~-(v13[0x1e0] == '\xff'))) & 0xffff0000ffff;
                    v6 = (undefined6)CONCAT14(~-(v13[600] == '\xff'),(unsigned int)CONCAT12(~-(v13[600] == '\xff'),(unsigned short)(unsigned char)~-(v13[0x240] == '\xff'))) & 0xffff0000ffff;
                    v36 += (unsigned long)(~-(v13[0x150] == '\xff') & 1);
                    v37 += (unsigned long)(~-(v13[0x168] == '\xff') & 1);
                    v26 += (unsigned long)(~-(v13[0x120] == '\xff') & 1);
                    v27 += (unsigned long)(~-(v13[0x138] == '\xff') & 1);
                    v28 += (unsigned long)(~-(v13[0xf0] == '\xff') & 1);
                    v29 += (unsigned long)(~-(v13[0x108] == '\xff') & 1);
                    v32 += (unsigned long)(~-(v13[0x90] == '\xff') & 1);
                    v33 += (unsigned long)(~-(v13[0xa8] == '\xff') & 1);
                    v24 += (unsigned long)((unsigned char)v2 & 1);
                    v25 += (unsigned long)((unsigned char)(v2 >> 0x20) & 1);
                    v22 += (unsigned long)(~-(v13[0x60] == '\xff') & 1);
                    v23 += (unsigned long)(~-(v13[0x78] == '\xff') & 1);
                    v20 += (unsigned long)(~-(v13[0x30] == '\xff') & 1);
                    v21 += (unsigned long)(~-(v13[0x48] == '\xff') & 1);
                    v16 += (unsigned long)((unsigned char)v1 & 1);
                    v10 += (unsigned long)((unsigned char)(v1 >> 0x20) & 1);
                    v46 += (unsigned long)(~-(v13[0x2d0] == '\xff') & 1);
                    v47 += (unsigned long)(~-(v13[0x2e8] == '\xff') & 1);
                    v40 += (unsigned long)(~-(v13[0x2a0] == '\xff') & 1);
                    v41 += (unsigned long)(~-(v13[0x2b8] == '\xff') & 1);
                    v42 += (unsigned long)(~-(v13[0x270] == '\xff') & 1);
                    v43 += (unsigned long)(~-(v13[0x288] == '\xff') & 1);
                    v44 += (unsigned long)(~-(v13[0x210] == '\xff') & 1);
                    v45 += (unsigned long)(~-(v13[0x228] == '\xff') & 1);
                    v34 += (unsigned long)((unsigned char)v6 & 1);
                    v35 += (unsigned long)((unsigned char)(v6 >> 0x20) & 1);
                    v38 += (unsigned long)((unsigned char)v5 & 1);
                    v39 += (unsigned long)((unsigned char)(v5 >> 0x20) & 1);
                    v48 += (unsigned long)(~-(v13[0x1b0] == '\xff') & 1);
                    v49 += (unsigned long)(~-(v13[0x1c8] == '\xff') & 1);
                    v30 += (unsigned long)((unsigned char)v4 & 1);
                    v31 += (unsigned long)((unsigned char)(v4 >> 0x20) & 1);
                    v13 = &v13[0x300];
                    v19 -= 0x20;
                  } while (v19);
                  v16 = v30 + v16 + v34 + v24 + v38 + v22 + v40 + v26 + v48 + v20 + v42 + v28 + v44 + v32 + v46 + v36 + v31 + v10 + v35 + v25 + v39 + v23 + v41 + v27 + v49 + v21 + v43 + v29 + v45 + v33 + v47 + v37;
                  if (v14 == v15) goto label_103561688;
                  v19 = v15;
                  if (!(v14 & 0x18)) goto label_103561aa0;
                }
                else {
                  v16 = 0;
                  v19 = 0;
                }
                v15 = v14 & 0xfffffffffffffff8;
                v20 = 0;
                v21 = 0;
                v22 = 0;
                v10 = v19 - v15;
                v13 = &v12[v19 * 0x18 + 0x60];
                v23 = 0;
                v24 = 0;
                v25 = 0;
                v26 = 0;
                do {
                  v3 = CONCAT12(~-(v13[-0x48] == '\xff'),CONCAT11(~-(v13[-0x48] == '\xff'),~-(v13[-0x60] == '\xff'))) & 0xff00ff;
                  v1 = (undefined6)CONCAT14((char)(v3 >> 0x10),(unsigned int)v3) & 0xffff0000ffff;
                  v2 = (undefined6)CONCAT14(~-(v13[0x18] == '\xff'),(unsigned int)CONCAT12(~-(v13[0x18] == '\xff'),(unsigned short)(unsigned char)~-(*v13 == '\xff'))) & 0xffff0000ffff;
                  v25 += (unsigned long)(~-(v13[0x30] == '\xff') & 1);
                  v26 += (unsigned long)(~-(v13[0x48] == '\xff') & 1);
                  v21 += (unsigned long)((unsigned char)v2 & 1);
                  v22 += (unsigned long)((unsigned char)(v2 >> 0x20) & 1);
                  v23 += (unsigned long)(~-(v13[-0x30] == '\xff') & 1);
                  v24 += (unsigned long)(~-(v13[-0x18] == '\xff') & 1);
                  v16 += (unsigned long)((unsigned char)v1 & 1);
                  v20 += (unsigned long)((unsigned char)(v1 >> 0x20) & 1);
                  v13 = &v13[0xc0];
                  v10 += 8;
                } while (v10);
                v16 = v16 + v21 + v23 + v25 + v20 + v22 + v24 + v26;
                if (v14 == v15) goto label_103561688;
              }
              else {
                v15 = 0;
                v16 = 0;
              }
label_103561aa0:
              v10 = v14 - v15;
              v12 = &v12[v15 * 0x18];
              do {
                v13 = &v12[0x18];
                if (*v12 != '\xff')
                  v16 += 1;
                v10 -= 1;
                v12 = v13;
              } while (v10);
            }
            else {
              v16 = 0;
            }
          }
          else {
            v16 = 1;
          }
        }
label_103561688:
        v7 = v16 + v7;
        v8 += 1;
      } while (v8 != v18);
    }
    v17 += 1;
    if (v17 == ((long *)a0)[6])
      return v7;
  }
}

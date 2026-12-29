// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::transcript::parse_message_range
// Address: 0x10508ff00; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCsd3o7nXBhynO_6thread10transcript19parse_message_range(unsigned long *a0,unsigned char *a1,long a2)
{
  unsigned int v1 [2]; // stack - 0x78 | w8
  unsigned char *v2; // stack - 0x60 | x0 | x10 | x20
  unsigned long v3; // x0
  unsigned char v4; // w11 | w8
  unsigned int v5; // w0 | w8
  unsigned long v6; // x8
  unsigned char *v7; // stack - 0x60 | x0 | x10 | x20
  unsigned char *v8; // x10 | x11
  unsigned long v9; // x11 | x8
  unsigned long v10; // x11
  unsigned long v11; // x12 | x9
  unsigned int v12; // w13 | w14
  long v13; // stack - 0x48 | stack - 0x58 | stack - 0x70 | x1 | x21 | x9
  long v14; // stack - 0x68 | x8
  long v15; // stack - 0x48 | stack - 0x58 | x1 | x21 | x9
  unsigned long v16; // stack - 0x50
  long v17; // stack - 0x48 | stack - 0x58 | x1 | x21 | x9
  unsigned long v18; // stack - 0x40
  char v19; // stack - 0x38
  
  v16 = 0;
  v19 = 1;
  v18 = 0x2d0000002d;
  v2 = a1;
  v15 = a2;
  v17 = a2;
  __RNvXs_NtNtCs8Mbv00yxnRz_4core3str7patternNtB4_12CharSearcherNtB4_8Searcher10next_match(v1,&v2);
  if (v1[0] & 1) { // branch-flip
    a2 -= v14;
    v7 = &a1[v14];
    if (v13 == 1) goto label_10508ff80;
label_10508ff64:
    if (v13) {
      v4 = *a1;
      goto label_10508ff98;
    }
label_105090110:
    v5 = 0;
  }
  else {
    v7 = a1;
    v13 = a2;
    if (a2 != 1) goto label_10508ff64;
label_10508ff80:
    v4 = *a1;
    v5 = 1;
    if ((v4 != 0x2b) && (v4 != 0x2d)) {
label_10508ff98:
      if (v4 == 0x2b)
        a1 = &a1[1];
      v11 = v13 - (unsigned long)(v4 == 0x2b);
      if (0x11 <= v11) { // branch-flip
        v6 = 0;
        do {
          if (!v11) goto label_10508ffdc;
          v8 = &a1[1];
          v12 = *a1;
          if (SUB168(ZEXT816(v6) * ZEXT816(10),8)) goto label_105090154;
          v12 -= 0x30;
          if (10 <= v12) goto label_105090108;
          v9 = v6 * 10;
          v6 = v9 + v12;
          v11 -= 1;
          a1 = v8;
        } while (!CARRY8(v9,(unsigned long)v12));
      }
      else {
        v6 = 0;
        while (v11) {
          v8 = &a1[1];
          if (9 < (unsigned int)*a1 - 0x30) goto label_105090108;
          v6 = v6 * 10 + ((unsigned int)*a1 - 0x30);
          v11 -= 1;
          a1 = v8;
        }
label_10508ffdc:
        if (a2 != 1) { // branch-flip
          if (!a2) goto label_105090110;
          v4 = *v7;
        }
        else {
          v4 = *v7;
          v5 = 1;
          if ((v4 == 0x2b) || (v4 == 0x2d)) goto label_105090114;
        }
        if (v4 == 0x2b)
          v7 = &v7[1];
        v11 = a2 - (unsigned long)(v4 == 0x2b);
        if (v11 <= 0x10) {
          if (v11) {
            v9 = 0;
            do {
              v8 = &v7[1];
              if (9 < (unsigned int)*v7 - 0x30) goto label_105090108;
              v9 = v9 * 10 + ((unsigned int)*v7 - 0x30);
              v11 -= 1;
              v7 = v8;
            } while (v11);
label_10509008c:
            if ((v6 - 1 < v9) && (v9 - v6 <= 0x13)) {
              a0[1] = v6;
              a0[2] = v9;
              *a0 = 0;
              return;
            }
          }
          v3 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsd3o7nXBhynO_6thread("message range must contain 1 to 20 positive message numbersa buffer anchor always encodes",0x3b);
          goto label_105090118;
        }
        v9 = 0;
        do {
          if (!v11) goto label_10509008c;
          v8 = &v7[1];
          v12 = *v7;
          if (SUB168(ZEXT816(v9) * ZEXT816(10),8)) goto label_105090154;
          v12 -= 0x30;
          if (10 <= v12) goto label_105090108;
          v10 = v9 * 10;
          v9 = v10 + v12;
          v11 -= 1;
          v7 = v8;
        } while (!CARRY8(v10,(unsigned long)v12));
      }
      v5 = 2;
    }
  }
  goto label_105090114;
label_105090108:
  v5 = 1;
  goto label_105090114;
label_105090154:
  v5 = 1;
  if (v12 - 0x30 <= 9)
    v5 = 2;
label_105090114:
  v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error13ParseIntErrorE4fromCsd3o7nXBhynO_6thread(v5);
label_105090118:
  *a0 = 1;
  a0[1] = v3;
  return;
}

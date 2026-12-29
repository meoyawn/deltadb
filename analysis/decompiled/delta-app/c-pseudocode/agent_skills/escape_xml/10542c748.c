// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::escape_xml
// Address: 0x10542c748; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills10escape_xml(long *a0,unsigned char *a1,long a2)
{
  unsigned long v1; // x9
  unsigned long v2; // x2 | x9
  unsigned int v3; // w11
  unsigned char v4; // tmp
  unsigned char v5; // w11
  long v6; // d0 | stack - 0x78 | x10 | x9
  unsigned char *v7; // stack - 0x80 | x0 | x10
  long v8; // stack - 0x68 | stack - 0x88 | x1
  long v9; // stack - 0x70 | x9
  unsigned char *v10; // stack - 0x80 | x0 | x10
  unsigned int v11; // w11 | w26
  long v12; // q0 | stack - 0x70 | x9
  long v13; // stack - 0x68 | x1 | x9
  
  v6 = 0;
  v12 = 1;
  v13 = 0;
  if (a2) {
    v8 = 0;
    v9 = 1;
    v7 = a1;
    do {
      v10 = &v7[1];
      v11 = *v7;
      if ('\0' <= (char)*v7) { // branch-flip
        if (0x27 <= v11) goto label_10542c868;
label_10542c8d0:
        if (v11 == 0x22) {
          if ((unsigned long)(v6 - v8) < 6) {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,6,1,1);
            v8 = v13;
            v9 = v12;
          }
          *(unsigned short *)&((unsigned int *)(v9 + v8))[1] = 0x3b74;
          *(unsigned int *)(v9 + v8) = 0x6f757126;
          goto label_10542c7dc;
        }
        if (v11 != 0x26) goto label_10542c928;
        if ((unsigned long)(v6 - v8) < 5) {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,5,1,1);
          v8 = v13;
        }
        *(unsigned int *)(v12 + v8) = 0x706d6126;
        *(char *)&((unsigned int *)(v12 + v8))[1] = 0x3b;
        v8 += 5;
        v9 = v12;
      }
      else {
        if (0xe0 <= v11) { // branch-flip
          v3 = v7[2] & 0x3f | (v7[1] & 0x3f) << 6;
          if (0xf0 <= v11) { // branch-flip
            v10 = &v7[4];
            v11 = v7[3] & 0x3f | v3 << 6 | (v11 & 7) << 0x12;
          }
          else {
            v10 = &v7[3];
            v11 = v3 | (v11 & 0x1f) << 0xc;
          }
        }
        else {
          v10 = &v7[2];
          v11 = v7[1] & 0x3f | (v11 & 0x1f) << 6;
        }
        if (v11 <= 0x26) goto label_10542c8d0;
label_10542c868:
        if (v11 != 0x27) { // branch-flip
          if (v11 != 0x3c) { // branch-flip
            if (v11 != 0x3e) { // branch-flip
label_10542c928:
              if (0x80 <= v11) { // branch-flip
                v1 = 3;
                if (0x10000 <= v11)
                  v1 = 4;
                v2 = 2;
                if (0x800 <= v11)
                  v2 = v1;
                if ((unsigned long)(v6 - v8) < v2)
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,v2,1,1);
                v5 = (unsigned char)v11 & 0x3f | 0x80;
                v7 = (unsigned char *)(v12 + v8);
                v9 = v12;
                if (0x800 <= v11) { // branch-flip
                  v4 = (unsigned char)(v11 >> 6) & 0x3f | 0x80;
                  if (v11 >> 0x10) { // branch-flip
                    *v7 = (unsigned char)(v11 >> 0x12) | 0xf0;
                    v7[1] = (unsigned char)(v11 >> 0xc) & 0x3f | 0x80;
                    v7[2] = v4;
                    v7[3] = v5;
                    v8 += 4;
                  }
                  else {
                    *v7 = (unsigned char)(v11 >> 0xc) | 0xe0;
                    v7[1] = v4;
                    v7[2] = v5;
                    v8 += 3;
                  }
                }
                else {
                  *v7 = (unsigned char)(v11 >> 6) | 0xc0;
                  v7[1] = v5;
                  v8 += 2;
                }
              }
              else {
                if (v6 == v8)
                  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,1,1,1);
                *(unsigned char *)(v12 + v8) = v11;
                v8 += 1;
                v9 = v12;
              }
            }
            else {
              if ((unsigned long)(v6 - v8) < 4) {
                __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,4,1,1);
                v8 = v13;
                v9 = v12;
              }
              *(unsigned int *)(v9 + v8) = 0x3b746726;
              v8 += 4;
            }
          }
          else {
            if ((unsigned long)(v6 - v8) < 4) {
              __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,4,1,1);
              v8 = v13;
            }
            *(unsigned int *)(v12 + v8) = 0x3b746c26;
            v8 += 4;
            v9 = v12;
          }
        }
        else {
          if ((unsigned long)(v6 - v8) < 6) {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECswNYa5su7Pa_12agent_skills(&v6,v8,6,1,1);
            v8 = v13;
            v9 = v12;
          }
          *(unsigned short *)&((unsigned int *)(v9 + v8))[1] = 0x3b73;
          *(unsigned int *)(v9 + v8) = 0x6f706126;
label_10542c7dc:
          v8 += 6;
        }
      }
      v7 = v10;
      v13 = v8;
    } while (v10 != &a1[a2]);
  }
  *a0 = v6;
  a0[1] = v12;
  a0[2] = v13;
  return;
}

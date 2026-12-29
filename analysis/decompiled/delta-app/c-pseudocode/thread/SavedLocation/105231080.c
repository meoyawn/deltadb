// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread::SavedLocation>::is_range
// Address: 0x105231080; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned int __RNvMsg_Csd3o7nXBhynO_6threadNtB5_13SavedLocation8is_range(unsigned char *a0)
{
  unsigned char *v1; // x1 | x12 | x13 | x19
  unsigned long v2; // x10 | x9
  unsigned char *v3; // x0 | x10 | x11 | x8
  long v4; // x10
  unsigned int v5; // w0 | w8
  unsigned int v6; // w0 | w8 | w9
  void *v7; // x0
  void *v8; // x1
  unsigned long v9; // x2 | x8 | x9
  unsigned char v10; // w20 | w21 | w8 | w9
  long v11; // x8 | x9
  unsigned long v12; // x8
  unsigned char v13; // w21 | w8 | w9
  unsigned long v14; // x9
  
  v13 = *a0;
  v10 = v13 - 3;
  if (v13 <= 2)
    v10 = 4;
  if (3 <= v10) {
    if (4 < v10) {
      if (v10 != 5)
        return 2;
      v10 = a0[8];
      if (1 < v10) {
        v6 = 0;
        if (v10 != 2)
          v6 = 2;
        return v6;
      }
      if (v10) {
        if (*(long *)&a0[0x98] != *(long *)&a0[0x128] || *(long *)&a0[0x90] != *(long *)&a0[0x120])
          return 1;
        return __RNvXs5_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB5_12BufferAnchorNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&a0[0x10],&a0[0xa0]) ^ 1;
      }
      v10 = a0[0x58];
      v13 = a0[0x148];
      if (v10 != 2) { // branch-flip
        if (v13 == 2)
          return 1;
        if (*(long *)&a0[0x50] != *(long *)&a0[0x140])
          return 1;
        if (v10 != v13)
          return 1;
        if (v10 & 1) { // branch-flip
          if (*(long *)&a0[0x61] != *(long *)&a0[0x151] || *(long *)&a0[0x59] != *(long *)&a0[0x149])
            return 1;
        }
        else if ((*(long *)&a0[0x59] != *(long *)&a0[0x149] || *(long *)&a0[0x61] != *(long *)&a0[0x151]) || *(int *)&a0[0x69] != *(int *)&a0[0x159])
          return 1;
        v11 = *(long *)&a0[0x70];
        v9 = *(unsigned long *)&a0[0x78];
        v4 = *(long *)&a0[0x160];
        if ((v11 != v4) && (v9 == *(unsigned long *)&a0[0x168])) {
          if (memcmp((void *)(v11 + 0x10),(void *)(v4 + 0x10),v9))
            return 1;
        }
        else {
          v6 = 0;
          if ((v11 != v4) || (v9 != *(unsigned long *)&a0[0x168])) {
            return v6 ^ 1; // return-dupe
          }
        }
      }
      else if (v13 != 2)
        return 1;
      v10 = a0[0x10];
      v13 = a0[0x100];
      if (v10 != 2) { // branch-flip
        if (v13 == 2)
          return 1;
        if (v10 != v13)
          return 1;
        if (v10 & 1) { // branch-flip
          v12 = *(unsigned long *)&a0[0x38];
          v9 = *(unsigned long *)&a0[0x20];
          if (v12 <= 1)
            v9 = v12;
          v14 = *(unsigned long *)&a0[0x128];
          v2 = *(unsigned long *)&a0[0x110];
          if (v14 <= 1)
            v2 = v14;
          if (v9 != v2)
            return 1;
          v1 = *(unsigned char **)&a0[0x108];
          if (v14 <= 1)
            v1 = &a0[0x108];
          v3 = *(unsigned char **)&a0[0x18];
          if (v12 <= 1)
            v3 = &a0[0x18];
          if (!(__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v3,v1,v9) & 1))
            return 1;
        }
        else if ((*(long *)&a0[0x11] != *(long *)&a0[0x101] || *(long *)&a0[0x19] != *(long *)&a0[0x109]) || *(int *)&a0[0x21] != *(int *)&a0[0x111])
          return 1;
        if (*(long *)&a0[0x40] != *(long *)&a0[0x130])
          return 1;
        if (a0[0x48] != a0[0x138])
          return 1;
      }
      else if (v13 != 2)
        return 1;
      v10 = a0[0x80];
      v11 = v10 - 2UL;
      if (v10 <= 2)
        v11 = 0;
      v13 = a0[0x170];
      v4 = 0;
      if (3 <= v13)
        v4 = v13 - 2UL;
      if (v11 != v4)
        return 1;
      if (2 <= v11) {
        if (v11 != 2) {
          v9 = *(unsigned long *)&a0[0x98];
          if (v9 != *(unsigned long *)&a0[0x188])
            return 1;
          v8 = *(void **)&a0[0x180];
          v7 = *(void **)&a0[0x90];
          return memcmp(v7,v8,v9) == 0 ^ 1;
        }
        if (a0[0x88] != a0[0x178])
          return 1;
        if (a0[0x88]) { // branch-flip
          v12 = *(unsigned long *)&a0[0xb0];
          v9 = *(unsigned long *)&a0[0x98];
          if (v12 <= 1)
            v9 = v12;
          v14 = *(unsigned long *)&a0[0x1a0];
          v2 = *(unsigned long *)&a0[0x188];
          if (v14 <= 1)
            v2 = v14;
          if (v9 != v2)
            return 1;
          v1 = *(unsigned char **)&a0[0x180];
          if (v14 <= 1)
            v1 = &a0[0x180];
          v3 = *(unsigned char **)&a0[0x90];
          if (v12 <= 1)
            v3 = &a0[0x90];
          if (!(__RNvXs2_NtNtCs8Mbv00yxnRz_4core5slice3cmpNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdINtB5_14SlicePartialEqBC_E17equal_same_lengthCsd3o7nXBhynO_6thread(v3,v1,v9) & 1))
            return 1;
        }
        else if ((*(long *)&a0[0x89] != *(long *)&a0[0x179] || *(long *)&a0[0x91] != *(long *)&a0[0x181]) || *(int *)&a0[0x99] != *(int *)&a0[0x189])
          return 1;
        if (*(long *)&a0[0xb8] != *(long *)&a0[0x1a8])
          return 1;
        return a0[0xc0] == a0[0x1b0] ^ 1;
      }
      if ((v11) || (2 < v13))
        return 0;
      if (v10 != v13)
        return 1;
      v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&a0[0x88],&a0[0x178]);
      v6 = 0;
      if (v10 == 2) {
        if (!v5) {
          return v6 ^ 1;
        }
        if (a0[0xf8] != a0[0x1e8])
          return 1;
        if (*(long *)&a0[0xd8] != *(long *)&a0[0x1c8])
          return 1;
        if (a0[0xe0] != a0[0x1d0])
          return 1;
        if (a0[0xe0]) { // branch-flip
          if (*(long *)&a0[0xe9] != *(long *)&a0[0x1d9] || *(long *)&a0[0xe1] != *(long *)&a0[0x1d1])
            return 1;
        }
        else if ((*(long *)&a0[0xe1] != *(long *)&a0[0x1d1] || *(long *)&a0[0xe9] != *(long *)&a0[0x1d9]) || *(int *)&a0[0xf1] != *(int *)&a0[0x1e1])
          return 1;
        if (*(long *)&a0[0xd0] != *(long *)&a0[0x1c0])
          return 1;
        v10 = a0[0x81];
        v13 = a0[0x171];
        return v10 == v13 ^ 1; // return-dupe
      }
      v6 = v5;
      return v6 ^ 1;
    }
    if (v10 != 3) {
      if (v13 != a0[0x110])
        return 1;
      v6 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&a0[8],&a0[0x118]);
      if ((v13 != 2) || (!v6)) {
        v5 = 0;
        if (v13 != 2)
          v5 = v6;
        if (!(v5 & 1))
          return 1;
      }
      else {
        if (a0[0x78] != a0[0x188])
          return 1;
        if (*(long *)&a0[0x58] != *(long *)&a0[0x168])
          return 1;
        if (a0[0x60] != a0[0x170])
          return 1;
        if (a0[0x60]) { // branch-flip
          if (*(long *)&a0[0x69] != *(long *)&a0[0x179] || *(long *)&a0[0x61] != *(long *)&a0[0x171])
            return 1;
        }
        else if ((*(long *)&a0[0x61] != *(long *)&a0[0x171] || *(long *)&a0[0x69] != *(long *)&a0[0x179]) || *(int *)&a0[0x71] != *(int *)&a0[0x181])
          return 1;
        if (*(long *)&a0[0x50] != *(long *)&a0[0x160])
          return 1;
        if (a0[1] != a0[0x111])
          return 1;
      }
      if (*(long *)&a0[0x108] != *(long *)&a0[0x218] || *(long *)&a0[0x100] != *(long *)&a0[0x210])
        return 1;
      v10 = a0[0x80];
      if (v10 != a0[400])
        return 1;
      v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&a0[0x88],&a0[0x198]);
      if (v10 != 2) // branch-flip
        v6 = v5;
      else {
        v6 = 0;
        if (v5) {
          if (a0[0xf8] != a0[0x208])
            return 1;
          if (*(long *)&a0[0xd8] != *(long *)&a0[0x1e8])
            return 1;
          if (a0[0xe0] != a0[0x1f0])
            return 1;
          if (a0[0xe0]) { // branch-flip
            if (*(long *)&a0[0xe9] != *(long *)&a0[0x1f9] || *(long *)&a0[0xe1] != *(long *)&a0[0x1f1])
              return 1;
          }
          else if ((*(long *)&a0[0xe1] != *(long *)&a0[0x1f1] || *(long *)&a0[0xe9] != *(long *)&a0[0x1f9]) || *(int *)&a0[0xf1] != *(int *)&a0[0x201])
            return 1;
          if (*(long *)&a0[0xd0] != *(long *)&a0[0x1e0])
            return 1;
          v10 = a0[0x81];
          v13 = a0[0x191];
          return v10 == v13 ^ 1;
        }
      }
      return v6 ^ 1;
    }
    v10 = 0x98;
    v11 = 8;
label_10523126c:
    v1 = &a0[v11];
    a0 = &a0[v10];
    if (*(long *)&v1[0x88] != *(long *)&a0[0x88] || *(long *)&v1[0x80] != *(long *)&a0[0x80])
      return 1;
    v10 = *v1;
    if (v10 != *a0) // branch-flip
      v6 = 0;
    else {
      v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&v1[8],&a0[8]);
      if (v10 != 2) // branch-flip
        v6 = v5;
      else {
        v6 = 0;
        if (v5) {
          if (v1[0x78] != a0[0x78])
            return 1;
          if (*(long *)&v1[0x58] != *(long *)&a0[0x58])
            return 1;
          if (v1[0x60] != a0[0x60])
            return 1;
          if (v1[0x60]) { // branch-flip
            if (*(long *)&v1[0x69] != *(long *)&a0[0x69] || *(long *)&v1[0x61] != *(long *)&a0[0x61])
              return 1;
          }
          else if ((*(long *)&v1[0x61] != *(long *)&a0[0x61] || *(long *)&v1[0x69] != *(long *)&a0[0x69]) || *(int *)&v1[0x71] != *(int *)&a0[0x71])
            return 1;
          if (*(long *)&v1[0x50] != *(long *)&a0[0x50])
            return 1;
          v10 = v1[1];
          v13 = a0[1];
          return v10 == v13 ^ 1;
        }
      }
    }
    return v6 ^ 1;
  }
  v11 = 0x38;
  if (v10) {
    if (v10 != 1) {
      v10 = 200;
      goto label_10523126c;
    }
    v11 = 8;
  }
  a0 = &a0[v11];
  v10 = *a0;
  if (v10 == a0[0x80]) {
    v5 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&a0[8],&a0[0x88]);
    v6 = v5;
    if (v10 == 2)
      v6 = 0;
    if (v10 != 2 || !v5) {
      return v6 ^ 1;
    }
    if (((a0[0x78] == a0[0xf8]) && (*(long *)&a0[0x58] == *(long *)&a0[0xd8])) && (a0[0x60] == a0[0xe0])) {
      if (a0[0x60]) { // branch-flip
        if (*(long *)&a0[0x69] != *(long *)&a0[0xe9] || *(long *)&a0[0x61] != *(long *)&a0[0xe1])
          return 1;
      }
      else if ((*(long *)&a0[0x61] != *(long *)&a0[0xe1] || *(long *)&a0[0x69] != *(long *)&a0[0xe9]) || *(int *)&a0[0x71] != *(int *)&a0[0xf1])
        return 1;
      if (*(long *)&a0[0x50] == *(long *)&a0[0xd0]) {
        v10 = a0[1];
        v13 = a0[0x81];
        return v10 == v13 ^ 1;
      }
    }
  }
  return 1;
}

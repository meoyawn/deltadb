// Generated c pseudocode; not original source.
// Address: 0x102fc12c4; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RINvXsC_NtCs3D23YHuNlAj_7deltadb5deltaNtB6_7ActorIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(unsigned char *a0,long *a1)
{
  unsigned long *v1; // x9
  unsigned long v2; // x8 | x9
  long v3; // x8 | x9
  long v4; // x10
  long v5; // x10 | x9
  unsigned long v6; // q0
  
  if (!(*a0 & 1)) {
    v3 = a1[2];
    v2 = *a1;
    if (v2 == v3) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v3,1,1,1);
      v3 = a1[2];
      v2 = *a1;
    }
    v4 = a1[1];
    *(char *)(v4 + v3) = 0x92;
    v5 = v3 + 1;
    a1[2] = v5;
    if (v2 != v5) { // branch-flip
      *(char *)(v4 + v5) = 0;
      v3 += 2;
      a1[2] = v3;
      if (v2 != v3) goto label_102fc13b8;
    }
    else {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v2,1,1,1);
      v4 = a1[1];
      v3 = a1[2];
      v2 = *a1;
      *(char *)(v4 + v3) = 0;
      v3 += 1;
      a1[2] = v3;
      if (v2 != v3) goto label_102fc13b8;
    }
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v2,1,1,1);
    v4 = a1[1];
    v3 = a1[2];
label_102fc13b8:
    *(char *)(v4 + v3) = 0xc4;
    v3 += 1;
    a1[2] = v3;
    v2 = *a1;
    if (v2 == v3) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v3,1,1,1);
      v3 = a1[2];
      v2 = *a1;
    }
    v5 = a1[1];
    *(char *)(v5 + v3) = 0x14;
    v3 += 1;
    a1[2] = v3;
    if ((unsigned long)(v2 - v3) < 0x14) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v3,0x14,1,1);
      v5 = a1[1];
      v3 = a1[2];
    }
    v1 = (unsigned long *)(v5 + v3);
    v6 = *(unsigned long *)&a0[9];
    *v1 = *(unsigned long *)&a0[1];
    v1[1] = v6;
    *(unsigned int *)&v1[2] = *(unsigned int *)&a0[0x11];
    a1[2] = v3 + 0x14;
    return 0;
  }
  v3 = a1[2];
  v2 = *a1;
  if (v2 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v3,1,1,1);
    v3 = a1[2];
    v2 = *a1;
  }
  v4 = a1[1];
  *(char *)(v4 + v3) = 0x92;
  v5 = v3 + 1;
  a1[2] = v5;
  if (v2 != v5) { // branch-flip
    *(char *)(v4 + v5) = 1;
    v3 += 2;
    a1[2] = v3;
    if (v2 != v3) goto label_102fc131c;
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v2,1,1,1);
    v4 = a1[1];
    v3 = a1[2];
    v2 = *a1;
    *(char *)(v4 + v3) = 1;
    v3 += 1;
    a1[2] = v3;
    if (v2 != v3) goto label_102fc131c;
  }
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v2,1,1,1);
  v4 = a1[1];
  v3 = a1[2];
label_102fc131c:
  *(char *)(v4 + v3) = 0xc4;
  v3 += 1;
  a1[2] = v3;
  v2 = *a1;
  if (v2 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v3,1,1,1);
    v3 = a1[2];
    v2 = *a1;
  }
  v5 = a1[1];
  *(char *)(v5 + v3) = 0x10;
  v3 += 1;
  a1[2] = v3;
  if ((unsigned long)(v2 - v3) < 0x10) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(a1,v3,0x10,1,1);
    v5 = a1[1];
    v3 = a1[2];
  }
  v6 = *(unsigned long *)&a0[9];
  *(unsigned long *)(v5 + v3) = *(unsigned long *)&a0[1];
  ((unsigned long *)(v5 + v3))[1] = v6;
  a1[2] = v3 + 0x10;
  return 0;
}

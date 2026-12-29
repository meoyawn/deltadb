// Generated c pseudocode; not original source.
// Address: 0x105d89174; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvXsf_NtCs3D23YHuNlAj_7deltadb7historyNtB5_12DeltaBatchIdNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(void *a0,unsigned long *a1)
{
  unsigned long v1; // tmp
  char *v2; // stack - 0x40 | x10 | x8
  char *v3; // sp | stack - 0x30 | x8
  unsigned long v4; // stack - 0x38 | x9
  char *v5; // stack - 0x40 | x10
  unsigned long v6; // stack - 0x38 | x9
  void *v7; // stack - 0x28 | x9
  void *v8; // stack - 0x20 | x0 | x8
  void *v9; // stack - 0x18
  
  v3 = &v2;
  v2 = &((char *)a0)[8];
  if (*v2 == '\x01') {
    v1 = (*(unsigned long *)((long)a0 + 9) & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)((long)a0 + 9) & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v4 = v1 >> 0x20 | v1 << 0x20;
    v1 = (*(unsigned long *)((long)a0 + 0x11) & 0xff00ff00ff00ff00) >> 8 | (*(unsigned long *)((long)a0 + 0x11) & 0xff00ff00ff00ff) << 8;
    v1 = (v1 & 0xffff0000ffff0000) >> 0x10 | (v1 & 0xffff0000ffff) << 0x10;
    v5 = (char *)(v1 >> 0x20 | v1 << 0x20);
    if (!v4 && !CARRY8(v4 - 1,(unsigned long)((char *)0x3e8 <= v5))) {
      v7 = __RNvXNtNtCs8Mbv00yxnRz_4core3fmt3numoNtB4_7Display3fmt;
      v2 = v5;
      v6 = v4;
      v9 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt; // return-dupe
      v8 = a0;
      __RNvNtCs8Mbv00yxnRz_4core3fmt5write(*a1,a1[1],0x10943cf7f,&v3);
      return;
    }
  }
  v7 = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtRNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdNtB6_7Display3fmtBA_;
  v9 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v8 = a0;
  __RNvNtCs8Mbv00yxnRz_4core3fmt5write(*a1,a1[1],0x10943cf7f,&v3);
  return;
}

// Generated c pseudocode; not original source.
// Address: 0x1062f7210; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
unsigned long __RNvMs_NtNtCs3D23YHuNlAj_7deltadb7storage5stateNtB4_10NodeHandle15load_from_bytes(void *a0) // early-return
{
  unsigned __int128 v1; // x1:x0
  
  if (((long *)a0)[2])
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("Node is already loadedNode must be loaded to serializefailed to write the buffered data",0x2d,0x10994e1a8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  v1 = __RNvMNtNtCs3D23YHuNlAj_7deltadb7storage8registryNtB2_19PersistenceRegistry11deserialize(((unsigned short *)a0)[0x18]);
  if (SUB168(v1,0) & 1)
    return SUB168(v1,8);
  ((unsigned long *)a0)[2] = SUB168(v1,8);
  return 0;
}

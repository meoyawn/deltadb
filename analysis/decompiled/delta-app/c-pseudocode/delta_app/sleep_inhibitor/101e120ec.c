// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::sleep_inhibitor::SleepInhibitor>::acquire
// Address: 0x101e120ec; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvMs_NtCsf6Ugp14WWaS_9delta_app15sleep_inhibitorNtB4_14SleepInhibitor7acquire(struct_107 *a0,unsigned long a1)
{
  long v1; // x10
  long v2; // x12 | x9
  bool v3; // tmp
  void *v4; // pc
  long v5; // stack - 0x38 | x8
  long v6; // tmp_ldxn | x12 | x8 | x9
  long *v7; // x1
  long *v8; // x19
  unsigned long v9; // stack - 0x30
  long v10; // stack - 0x28 | x8
  
  __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App7windows(&v5,a1);
  __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderNtNtCsf6Ugp14WWaS_9delta_app15sleep_inhibitor7CommandE10do_send_nbB18_(&a0->field_0x8,2,v10 != 0);
  if (v5)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v5 * 0x28,8);
  v8 = a0->field_0x0;
  LOAcquire();
  v8[2] = v8[2] + 1;
  LORelease();
  __RNvMsi_NtCs5IxHEF41lnq_15futures_channel4mpscINtB5_15UnboundedSenderNtNtCsf6Ugp14WWaS_9delta_app15sleep_inhibitor7CommandE10do_send_nbB18_(&a0->field_0x8,0);
  v7 = a0->field_0x8;
  if (v7) {
    v6 = v7[5];
    do {
      if (v6 == 0x3fffffffffffffff) {
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic("cannot clone `Sender` -- too many outstanding sendersConnectionRefusedConnectionResetHostUnreachableNetworkUnreachableConnectionAbortedNotConnectedAddrInUseNetworkDownBrokenPipeAlreadyExistsWouldBlockNotADirectoryIsADirectoryDirectoryNotEmptyReadOnlyFilesystemFilesystemLoopStaleNetworkFileHandleInvalidInputInvalidDataWriteZeroStorageFullNotSeekableQuotaExceededFileTooLargeResourceBusyExecutableFileBusyCrossesDevicesTooManyLinksInvalidFilenameArgumentListTooLongInterruptedUnsupportedUnexpectedEofOutOfMemoryInProgressOtherUncategorizedInvalidEncodingInvalidLengthdescription() is deprecated; use Display",0x35,0x1095fcc00);
        v4 = (void *)SoftwareBreakpoint(1,0x101e121dc); // jump-as-call, return-dupe
        return (long *)(*v4)();
      }
      v1 = v6 + 1;
      v2 = v7[5];
      v3 = v2 != v6;
      v6 = v2;
    } while (v3);
    v7[5] = v1;
    v6 = *v7;
    *v7 = v6 + 1;
    if (v6 < 0) {
      v4 = (void *)SoftwareBreakpoint(1,0x101e121dc);
      return (long *)(*v4)();
    }
  }
  v6 = *v8;
  *v8 = v6 + 1;
  if (0 <= v6)
    return v8;
  v4 = (void *)SoftwareBreakpoint(1,0x101e121dc);
  return (long *)(*v4)();
}

// Requested: 1415cb6b0
// Entry: 1415cb6b0
// End: 1415cb790
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

longlong FUN_1415cb6b0(longlong param_1)

{
  int iVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  uint uVar5;
  
  if (param_1 != 0) {
    iVar1 = *(int *)(param_1 + 0xc);
    if (iVar1 < _DAT_1461958d4) {
      uVar5 = iVar1 >> 0x1f & 0xffff;
      uVar2 = iVar1 + uVar5;
      lVar3 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
              (longlong)(int)((uVar2 & 0xffff) - uVar5) * 0x18;
    }
    else {
      lVar3 = 0;
    }
    if ((*(uint *)(lVar3 + 8) >> 0x1d & 1) == 0) {
      lVar3 = *(longlong *)(param_1 + 0x240);
      if (lVar3 != 0) {
        lVar4 = FUN_141aef960();
        if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) {
          return lVar3;
        }
      }
      lVar3 = *(longlong *)(param_1 + 600);
      if (lVar3 != 0) {
        lVar4 = FUN_141adcbd0();
        if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
           (*(longlong *)
             (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
             (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) {
          lVar3 = *(longlong *)(lVar3 + 0x228);
          if (lVar3 != 0) {
            lVar4 = FUN_141aef960();
            if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar4 + 0x38) * 8) == lVar4 + 0x30)) {
              iVar1 = *(int *)(lVar3 + 0xc);
              if (iVar1 < _DAT_1461958d4) {
                uVar5 = iVar1 >> 0x1f & 0xffff;
                uVar2 = iVar1 + uVar5;
                lVar4 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                        (longlong)(int)((uVar2 & 0xffff) - uVar5) * 0x18;
              }
              else {
                lVar4 = 0;
              }
              if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
                return lVar3;
              }
            }
          }
          return 0;
        }
      }
    }
  }
  return 0;
}


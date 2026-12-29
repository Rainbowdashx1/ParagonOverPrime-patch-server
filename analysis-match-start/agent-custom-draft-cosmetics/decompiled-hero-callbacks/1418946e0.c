// Function: FUN_1418946e0
// Entry: 1418946e0
// Status: ok

void FUN_1418946e0(longlong param_1,undefined8 param_2)

{
  int iVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  uint uVar5;
  undefined8 auStackX_18 [2];
  
  lVar3 = FUN_14361e4a0(param_1,0);
  if (lVar3 != 0) {
    lVar4 = FUN_141adcbd0();
    if ((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8)
        == lVar4 + 0x30)) {
      iVar1 = *(int *)(lVar3 + 0xc);
      if (iVar1 < iRam00000001461958d4) {
        uVar5 = iVar1 >> 0x1f & 0xffff;
        uVar2 = iVar1 + uVar5;
        lVar4 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar2 >> 0x10) * 8) +
                (longlong)(int)((uVar2 & 0xffff) - uVar5) * 0x18;
      }
      else {
        lVar4 = 0;
      }
      if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
        FUN_141ae1520(lVar3,param_2);
        FUN_1415b2b70(*(undefined8 *)(param_1 + 0x2a8),*(undefined1 *)(param_1 + 0x2d0));
        auStackX_18[0] = param_2;
        FUN_140be68a0(param_1 + 0x2d8,auStackX_18);
      }
    }
  }
  return;
}



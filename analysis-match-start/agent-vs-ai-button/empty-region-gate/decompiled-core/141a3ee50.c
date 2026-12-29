// Entry: 141a3ee50
// Requested addresses: 141a3ee50
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141a3ee50(longlong param_1)

{
  int iVar1;
  uint uVar2;
  longlong lVar3;
  undefined8 uVar4;
  uint uVar5;
  longlong lStack_38;
  int iStack_30;
  undefined1 auStack_28 [32];
  
  lVar3 = FUN_1414e04a0();
  if (lVar3 != 0) {
    FUN_1414dbbd0(lVar3,&lStack_38);
    if ((1 < iStack_30) && (*(longlong *)(param_1 + 0x318) != 0)) {
      iVar1 = *(int *)(*(longlong *)(param_1 + 0x318) + 0xc);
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
        uVar4 = FUN_141ca4cc0(auStack_28,&lStack_38);
        (**(code **)(**(longlong **)(param_1 + 0x318) + 0x2d8))
                  (*(longlong **)(param_1 + 0x318),uVar4);
      }
    }
    if (lStack_38 != 0) {
      FUN_141ca4720();
    }
  }
  return;
}



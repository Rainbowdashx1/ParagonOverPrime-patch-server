// Entry: 143d91650
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_143d91650(longlong *param_1)

{
  int iVar1;
  uint uVar2;
  undefined8 uVar3;
  longlong lVar4;
  uint uVar5;
  
  func_0x0001433a1cc0();
  if (param_1[0x5d] != 0) {
    iVar1 = *(int *)(param_1[0x5d] + 0xc);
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
      return;
    }
  }
  uVar3 = FUN_143dfe5b0();
  lVar4 = (**(code **)(*param_1 + 0x620))(param_1,uVar3);
  param_1[0x5d] = lVar4;
  return;
}



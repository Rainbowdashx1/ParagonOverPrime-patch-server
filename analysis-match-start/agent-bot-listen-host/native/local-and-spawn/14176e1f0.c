// Entry: 14176e1f0
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14176e1f0(longlong param_1)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  uint uVar4;
  longlong lVar5;
  uint uVar6;
  
  lVar2 = *(longlong *)(param_1 + 0x228);
  if (lVar2 != 0) {
    lVar5 = FUN_141aef960();
    if (((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8)
         == lVar5 + 0x30)) && (*(char *)(lVar2 + 0x459) != '\0')) {
      return;
    }
  }
  lVar2 = *(longlong *)(param_1 + 2000);
  if (lVar2 != 0) {
    iVar1 = *(int *)(lVar2 + 0xc);
    if (iVar1 < _DAT_1461958d4) {
      uVar6 = iVar1 >> 0x1f & 0xffff;
      uVar4 = iVar1 + uVar6;
      lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
              (longlong)(int)((uVar4 & 0xffff) - uVar6) * 0x18;
    }
    else {
      lVar5 = 0;
    }
    if ((((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) && (*(longlong *)(lVar2 + 600) != param_1)) &&
       (cVar3 = func_0x0001416fb840(*(undefined8 *)(lVar2 + 0x788)), cVar3 == '\0')) {
      FUN_143585320(param_1,*(undefined8 *)(param_1 + 2000));
    }
  }
  return;
}



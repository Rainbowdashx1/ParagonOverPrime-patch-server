// Entry: 1414ee360
// Requested addresses: 1414ee360
// Status: ok

ulonglong FUN_1414ee360(longlong param_1)

{
  short sVar1;
  short sVar2;
  int iVar3;
  int iVar4;
  ulonglong in_RAX;
  undefined8 uVar5;
  undefined8 *puVar6;
  short *psVar7;
  longlong *plVar8;
  longlong lVar9;
  bool bVar10;
  longlong alStack_28 [2];
  longlong alStack_18 [2];
  
  if (*(longlong *)(param_1 + 0x28) == -1) {
    return in_RAX & 0xffffffffffffff00;
  }
  uVar5 = func_0x00014153d070();
  FUN_141534060(uVar5,alStack_18);
  if ((*(int *)(param_1 + 0x40) < 0) || (*(int *)(param_1 + 0x50) <= *(int *)(param_1 + 0x40))) {
    bVar10 = false;
  }
  else {
    uVar5 = func_0x00014153d070(param_1);
    puVar6 = (undefined8 *)FUN_141534060(uVar5,alStack_28);
    plVar8 = (longlong *)((longlong)*(int *)(param_1 + 0x40) * 0x80 + *(longlong *)(param_1 + 0x48))
    ;
    iVar3 = *(int *)(puVar6 + 1);
    iVar4 = (int)plVar8[1];
    if (iVar3 == iVar4) {
      if (iVar3 < 2) {
        bVar10 = true;
      }
      else {
        psVar7 = (short *)*puVar6;
        lVar9 = *plVar8 - (longlong)psVar7;
        do {
          sVar1 = *psVar7;
          sVar2 = *(short *)((longlong)psVar7 + lVar9);
          if (sVar1 != sVar2) break;
          psVar7 = psVar7 + 1;
        } while (sVar2 != 0);
        bVar10 = sVar1 == sVar2;
      }
    }
    else {
      bVar10 = iVar4 + iVar3 == 1;
    }
    if (alStack_28[0] != 0) {
      FUN_141ca4720();
    }
  }
  if (alStack_18[0] != 0) {
    FUN_141ca4720();
  }
  return (ulonglong)bVar10;
}



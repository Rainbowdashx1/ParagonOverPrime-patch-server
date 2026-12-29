// Function: FUN_141675a30
// Entry: 141675a30
// Status: ok

void FUN_141675a30(longlong param_1)

{
  int iVar1;
  longlong lVar2;
  uint uVar3;
  undefined4 uVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  uint uVar8;
  longlong *plVar9;
  int iVar10;
  longlong lVar11;
  int iVar12;
  longlong *plVar13;
  longlong *plVar14;
  undefined1 auStackX_10 [8];
  undefined1 auStackX_18 [8];
  longlong *plStackX_20;
  longlong *plStack_a8;
  int iStack_a0;
  int iStack_9c;
  undefined1 auStack_98 [88];
  
  plVar14 = (longlong *)0x0;
  plStack_a8 = (longlong *)0x0;
  iVar10 = 0;
  iStack_a0 = 0;
  iStack_9c = 0;
  iVar12 = 0;
  plVar13 = *(longlong **)(param_1 + 0x2a8);
  plVar9 = plVar13 + *(int *)(param_1 + 0x2b0);
  for (; plVar13 != plVar9; plVar13 = plVar13 + 1) {
    lVar2 = *plVar13;
    if (lVar2 != 0) {
      iVar1 = *(int *)(lVar2 + 0xc);
      if (iVar1 < iRam00000001461958d4) {
        uVar8 = iVar1 >> 0x1f & 0xffff;
        uVar3 = iVar1 + uVar8;
        lVar11 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                 (longlong)(int)((uVar3 & 0xffff) - uVar8) * 0x18;
      }
      else {
        lVar11 = 0;
      }
      if ((((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) && (*(char *)(lVar2 + 0x459) == '\0')) &&
         (*(char *)(lVar2 + 0x5dc) == '\0')) {
        plVar5 = (longlong *)func_0x00014178eea0(lVar2,auStackX_10);
        if (*plVar5 != 0) {
          puVar6 = (undefined8 *)func_0x00014178eea0(lVar2,auStackX_18);
          FUN_1417aa070(lVar2,*puVar6,1,0);
        }
        if (*(char *)(lVar2 + 0x5dc) == '\0') {
          lVar11 = (longlong)iVar10;
          iStack_a0 = iVar10 + 1;
          if (iVar12 < iStack_a0) {
            FUN_140813630(&plStack_a8,iVar10);
            plVar14 = plStack_a8;
            iVar12 = iStack_9c;
          }
          iVar10 = iStack_a0;
          plVar5 = plVar14 + lVar11 * 2;
          *plVar5 = 0;
          iVar1 = *(int *)(lVar2 + 0x330);
          uVar7 = *(undefined8 *)(lVar2 + 0x328);
          *(int *)(plVar5 + 1) = iVar1;
          plStackX_20 = plVar5;
          if (iVar1 == 0) {
            *(undefined4 *)((longlong)plVar5 + 0xc) = 0;
          }
          else {
            FUN_1408132f0(plVar5,iVar1,0);
            func_0x0001443f7454(*plVar5,uVar7);
          }
        }
      }
    }
  }
  if (*(char *)(param_1 + 0x2c8) == '\x06') {
    FUN_141668260(param_1,0x46,0xffffffff);
  }
  else {
    *(char *)(param_1 + 0x2c8) = *(char *)(param_1 + 0x2c8) + '\x01';
    FUN_141441b60(param_1 + 0x2a0);
    uVar4 = FUN_141674550(param_1,0x3c);
    *(undefined4 *)(param_1 + 0x188) = uVar4;
  }
  uVar7 = FUN_14165bdd0(auStack_98,param_1 + 0x2a0);
  FUN_141bbdc70(param_1,uVar7);
  plVar9 = plVar14;
  for (; iVar10 != 0; iVar10 = iVar10 + -1) {
    if (*plVar9 != 0) {
      FUN_141ca4720();
    }
    plVar9 = plVar9 + 2;
  }
  if (plVar14 != (longlong *)0x0) {
    FUN_141ca4720(plVar14);
  }
  return;
}



// Requested: 141676820
// Entry: 141676820
// End: 141676ac6
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141676820(longlong param_1)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  undefined4 uVar4;
  uint uVar5;
  undefined8 uVar6;
  longlong *plVar7;
  longlong lVar8;
  longlong lVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  uint uVar12;
  longlong *plVar13;
  longlong *plStackX_8;
  undefined1 auStackX_10 [8];
  undefined1 auStackX_18 [8];
  undefined1 auStackX_20 [8];
  longlong lStack_a8;
  undefined8 uStack_a0;
  longlong lStack_98;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined1 *puStack_50;
  
  puStack_50 = (undefined1 *)0x141676835;
  cVar3 = FUN_141a65c80(param_1,8);
  if (cVar3 == '\0') {
    puStack_50 = (undefined1 *)0x141676847;
    cVar3 = FUN_141a65c80(param_1,9);
    if (cVar3 == '\0') {
      plVar13 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
      plVar7 = plVar13 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
      for (; plVar13 != plVar7; plVar13 = plVar13 + 1) {
        lVar2 = *plVar13;
        if (lVar2 != 0) {
          puStack_50 = (undefined1 *)0x141676882;
          lVar8 = FUN_141aef960();
          if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
            iVar1 = *(int *)(lVar2 + 0xc);
            if (iVar1 < _DAT_1461958d4) {
              uVar12 = iVar1 >> 0x1f & 0xffff;
              uVar5 = iVar1 + uVar12;
              lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                      (longlong)(int)((uVar5 & 0xffff) - uVar12) * 0x18;
            }
            else {
              lVar8 = 0;
            }
            if (((((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && (*(char *)(lVar2 + 0x5dc) == '\0'))
                && (*(char *)(lVar2 + 0x459) == '\0')) &&
               (lVar8 = *(longlong *)(lVar2 + 0xe0), lVar8 != 0)) {
              puStack_50 = (undefined1 *)0x14167690c;
              lVar9 = FUN_141adcbd0();
              if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar8 + 0x10) + 0x38)) &&
                 (*(longlong *)
                   (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) +
                   (longlong)*(int *)(lVar9 + 0x38) * 8) == lVar9 + 0x30)) {
                puStack_50 = (undefined1 *)0x141676937;
                plVar10 = (longlong *)func_0x00014178eea0(lVar2,auStackX_10);
                if (*plVar10 == 0) {
                  puStack_50 = &LAB_141676956;
                  puVar11 = (undefined8 *)FUN_141791740(lVar2,auStackX_20);
                }
                else {
                  puStack_50 = (undefined1 *)0x14167694a;
                  puVar11 = (undefined8 *)func_0x00014178eea0(lVar2,auStackX_18);
                }
                puStack_50 = &LAB_141676964;
                FUN_141ae14d0(lVar8,*puVar11,1);
              }
            }
          }
        }
      }
      goto FUN_141668260;
    }
  }
  plVar13 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
  plVar7 = plVar13 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
  for (; plVar13 != plVar7; plVar13 = plVar13 + 1) {
    lVar2 = *plVar13;
    if (lVar2 != 0) {
      puStack_50 = (undefined1 *)0x1416769b1;
      lVar8 = FUN_141aef960();
      if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8
           ) == lVar8 + 0x30)) {
        iVar1 = *(int *)(lVar2 + 0xc);
        if (iVar1 < _DAT_1461958d4) {
          uVar12 = iVar1 >> 0x1f & 0xffff;
          uVar5 = iVar1 + uVar12;
          lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                  (longlong)(int)((uVar5 & 0xffff) - uVar12) * 0x18;
        }
        else {
          lVar8 = 0;
        }
        if (((((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && (*(char *)(lVar2 + 0x5dc) == '\0')) &&
            ((*(byte *)(lVar2 + 0x22a) & 8) == 0)) &&
           ((*(char *)(lVar2 + 0x459) == '\0' && (lVar8 = *(longlong *)(lVar2 + 0xe0), lVar8 != 0)))
           ) {
          puStack_50 = (undefined1 *)0x141676a48;
          lVar9 = FUN_141adcbd0();
          if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar8 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar9 + 0x38) * 8) == lVar9 + 0x30)) {
            puStack_50 = (undefined1 *)0x141676a73;
            plVar10 = (longlong *)func_0x00014178eea0(lVar2,auStackX_10);
            if (*plVar10 == 0) {
              puStack_50 = &LAB_141676a92;
              puVar11 = (undefined8 *)FUN_141791740(lVar2,auStackX_20);
            }
            else {
              puStack_50 = (undefined1 *)0x141676a86;
              puVar11 = (undefined8 *)func_0x00014178eea0(lVar2,auStackX_18);
            }
            puStack_50 = &LAB_141676aa0;
            FUN_141ae14d0(lVar8,*puVar11,1);
          }
        }
      }
    }
  }
FUN_141668260:
  auStackX_10[0] = 0x46;
  FUN_141a9c690();
  uVar6 = FUN_141a9c690();
  func_0x000141e329b0(uVar6,&plStackX_8,0x46);
  FUN_141d8d130(&plStackX_8,&lStack_a8);
  plStackX_8 = &lStack_98;
  lStack_98 = lStack_a8;
  lStack_a8 = 0;
  uStack_90 = (undefined4)uStack_a0;
  uStack_8c = uStack_a0._4_4_;
  uStack_a0 = 0;
  if (*(byte *)(param_1 + 0x1f8) < 0x46) {
    *(undefined1 *)(param_1 + 0x1f8) = 0x46;
    uVar4 = FUN_141674550(param_1,0x46);
    *(undefined4 *)(param_1 + 0x188) = uVar4;
    plVar7 = (longlong *)FUN_14144ab20(param_1,5);
    if (plVar7 != (longlong *)0x0) {
      FUN_14145c650(plVar7,1,0x46);
      (**(code **)(*plVar7 + 0x18))(plVar7);
    }
    cVar3 = FUN_141a65c80(param_1,0x140000008);
    if ((cVar3 != '\0') || (cVar3 = FUN_141a65c80(param_1,9), cVar3 != '\0')) {
      plVar13 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
      plVar7 = plVar13 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
      for (; plVar13 != plVar7; plVar13 = plVar13 + 1) {
        lVar2 = *plVar13;
        if (lVar2 != 0) {
          lVar8 = FUN_141aef960();
          if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
            iVar1 = *(int *)(lVar2 + 0xc);
            if (iVar1 < _DAT_1461958d4) {
              uVar12 = iVar1 >> 0x1f & 0xffff;
              uVar5 = iVar1 + uVar12;
              lVar8 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar5 >> 0x10) * 8) +
                      (longlong)(int)((uVar5 & 0xffff) - uVar12) * 0x18;
            }
            else {
              lVar8 = 0;
            }
            if (((*(uint *)(lVar8 + 8) >> 0x1d & 1) == 0) && ((*(byte *)(lVar2 + 0x22a) & 8) != 0))
            {
              puVar11 = (undefined8 *)func_0x00014178f2a0(lVar2,auStackX_20);
              uVar6 = FUN_14153bcd0(param_1);
              FUN_141537630(uVar6,&plStackX_8,*puVar11);
              func_0x0001417aa2b0(lVar2,plStackX_8);
            }
          }
        }
      }
    }
    FUN_14167e280(param_1);
    FUN_14165a1a0(param_1 + 0x1a8,&plStackX_8,auStackX_10,0);
    FUN_141687480(param_1);
  }
  if (lStack_98 != 0) {
    FUN_141ca4720();
  }
  return;
}


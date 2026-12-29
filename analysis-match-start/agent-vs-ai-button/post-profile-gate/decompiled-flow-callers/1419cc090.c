// Entry: 1419cc090
// Requested addresses: 1419cc090
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1419cc090(longlong param_1)

{
  code *pcVar1;
  byte bVar2;
  int iVar3;
  uint uVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong *plVar8;
  int iVar9;
  byte *pbVar10;
  uint uVar11;
  undefined *puVar12;
  code *pcVar13;
  undefined8 uStackX_8;
  undefined8 in_stack_ffffffffffffffd0;
  undefined4 uVar14;
  code *pcStack_18;
  ulonglong uStack_10;
  
  lVar5 = func_0x00014153d070();
  if (*(char *)(lVar5 + 0x234) != '\0') {
    FUN_141a39670(*(undefined8 *)(param_1 + 0x348),1);
    FUN_141a14bb0(*(undefined8 *)(param_1 + 0x348));
  }
  if (*(char *)(param_1 + 0x301) == '\0') {
    return;
  }
  FUN_143156f60(*(undefined8 *)(param_1 + 0x330),&pcStack_18);
  uVar14 = (undefined4)((ulonglong)in_stack_ffffffffffffffd0 >> 0x20);
  pcVar1 = pcStack_18 + (longlong)(int)uStack_10 * 8;
  for (pcVar13 = pcStack_18; pcVar13 != pcVar1; pcVar13 = pcVar13 + 8) {
    plVar8 = *(longlong **)pcVar13;
    if (plVar8 != (longlong *)0x0) {
      lVar5 = FUN_141b94f20();
      if (((*(int *)(lVar5 + 0x38) <= *(int *)(plVar8[2] + 0x38)) &&
          (*(longlong *)(*(longlong *)(plVar8[2] + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8) ==
           lVar5 + 0x30)) && ((char)plVar8[0x4f] == *(char *)(param_1 + 0x301))) {
        (**(code **)(*plVar8 + 0x4b8))(plVar8);
        func_0x0001418fdb10(plVar8);
      }
    }
    uVar14 = (undefined4)((ulonglong)in_stack_ffffffffffffffd0 >> 0x20);
  }
  if (pcStack_18 != (code *)0x0) {
    FUN_141ca4720(pcStack_18);
  }
  bVar2 = *(byte *)(param_1 + 0x301);
  if (*(int *)(param_1 + 0x268) != *(int *)(param_1 + 0x294)) {
    lVar5 = param_1 + 0x298;
    if (*(longlong *)(param_1 + 0x2a0) != 0) {
      lVar5 = *(longlong *)(param_1 + 0x2a0);
    }
    iVar3 = *(int *)(lVar5 + ((longlong)*(int *)(param_1 + 0x2a8) - 1U & (ulonglong)bVar2) * 4);
    if (iVar3 != -1) {
      lVar5 = *(longlong *)(param_1 + 0x260);
      iVar9 = iVar3;
      do {
        if (*(byte *)((longlong)iVar9 * 0x60 + lVar5) == bVar2) goto LAB_1419cc1f0;
        iVar9 = *(int *)((longlong)iVar9 * 0x60 + 0x58 + lVar5);
      } while (iVar9 != -1);
    }
  }
  uVar6 = func_0x0001414a7540(param_1);
  lVar5 = FUN_1414a5920(uVar6,(ulonglong)bVar2);
  if (lVar5 == 0) {
    uVar6 = func_0x0001414a7540(param_1);
    lVar5 = FUN_1414a5920(uVar6,1);
    if (lVar5 == 0) {
      return;
    }
    if (*(int *)(lVar5 + 0x38) == 0) goto LAB_1419cc239;
    puVar12 = *(undefined **)(lVar5 + 0x30);
  }
  else if (*(int *)(lVar5 + 0x38) == 0) {
LAB_1419cc239:
    puVar12 = &DAT_1444f7a80;
  }
  else {
    puVar12 = *(undefined **)(lVar5 + 0x30);
  }
  uVar6 = FUN_141b94f20();
  uVar14 = 0;
  lVar5 = FUN_141f7de10(uVar6,param_1,puVar12,0,0,0);
  goto LAB_1419cc26a;
  while (iVar3 = *(int *)(pbVar10 + 0x58), iVar3 != -1) {
LAB_1419cc1f0:
    pbVar10 = (byte *)((longlong)iVar3 * 0x60 + lVar5);
    if (*pbVar10 == bVar2) goto LAB_1419cc20c;
  }
  pbVar10 = (byte *)0x0;
LAB_1419cc20c:
  lVar5 = *(longlong *)(pbVar10 + 0x30);
LAB_1419cc26a:
  if (lVar5 == 0) {
    return;
  }
  lVar7 = FUN_141b94f20();
  if (lVar7 == 0) {
    return;
  }
  if (*(int *)(lVar5 + 0x38) < *(int *)(lVar7 + 0x38)) {
    return;
  }
  if (*(longlong *)(*(longlong *)(lVar5 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8) !=
      lVar7 + 0x30) {
    return;
  }
  uStackX_8 = 0;
  lVar7 = FUN_141b94f20();
  if (lVar7 != 0) {
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(lVar5 + 0x38)) &&
       (*(longlong *)(*(longlong *)(lVar5 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8) ==
        lVar7 + 0x30)) goto LAB_1419cc2d2;
  }
  lVar5 = 0;
LAB_1419cc2d2:
  plVar8 = (longlong *)FUN_14314c2a0(param_1,lVar5,uStackX_8);
  if (plVar8 != (longlong *)0x0) {
    lVar5 = FUN_141b94f20();
    if ((*(int *)(lVar5 + 0x38) <= *(int *)(plVar8[2] + 0x38)) &&
       (*(longlong *)(*(longlong *)(plVar8[2] + 0x30) + (longlong)*(int *)(lVar5 + 0x38) * 8) ==
        lVar5 + 0x30)) {
      iVar3 = *(int *)((longlong)plVar8 + 0xc);
      if (iVar3 < _DAT_1461958d4) {
        uVar11 = iVar3 >> 0x1f & 0xffff;
        uVar4 = iVar3 + uVar11;
        lVar5 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                (longlong)(int)((uVar4 & 0xffff) - uVar11) * 0x18;
      }
      else {
        lVar5 = 0;
      }
      if ((*(uint *)(lVar5 + 8) >> 0x1d & 1) == 0) {
        *(undefined1 *)(plVar8 + 0x4f) = *(undefined1 *)(param_1 + 0x301);
        lVar5 = FUN_143139140(*(undefined8 *)(param_1 + 0x330),plVar8);
        if (lVar5 != 0) {
          lVar7 = FUN_1431ade90();
          if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar5 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar5 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) {
            pcStack_18 = (code *)0x0;
            uStack_10 = 0;
            FUN_143195510(lVar5,&pcStack_18);
            FUN_14318ed20(lVar5,1);
            pcStack_18 = (code *)0x0;
            uStack_10 = 0x3f8000003f800000;
            FUN_14318e9e0(lVar5,&pcStack_18);
            FUN_143199700(lVar5,*(undefined1 *)((longlong)plVar8 + 0x279));
          }
        }
        *(longlong **)(param_1 + 0x310) = plVar8;
        FUN_141d7e0a0(&uStackX_8,&UNK_144619610,1);
        lVar5 = FUN_141a5d020(*(undefined8 *)(param_1 + 0x310),&uStackX_8);
        if (lVar5 != 0) {
          iVar3 = *(int *)(lVar5 + 0xc);
          if (iVar3 < _DAT_1461958d4) {
            uVar11 = iVar3 >> 0x1f & 0xffff;
            uVar4 = iVar3 + uVar11;
            lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                    (longlong)(int)((uVar4 & 0xffff) - uVar11) * 0x18;
          }
          else {
            lVar7 = 0;
          }
          if (((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) &&
             (lVar5 = FUN_143173e50(*(undefined8 *)(param_1 + 0x310),lVar5,0,1,0,
                                    CONCAT44(uVar14,0x3f800000),0), lVar5 != 0)) {
            pcStack_18 = _guard_check_icall;
            uStack_10 = uStack_10 & 0xffffffff00000000;
            FUN_141519cb0(lVar5 + 0x380,&uStackX_8,param_1,&pcStack_18);
          }
        }
        (**(code **)(*plVar8 + 0x4b0))(plVar8);
      }
    }
  }
  return;
}



// Function: FUN_14188fe40
// Entry: 14188fe40
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14188fe40(longlong *param_1,byte param_2)

{
  longlong *plVar1;
  char cVar2;
  char cVar3;
  uint uVar4;
  int iVar5;
  int iVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  undefined8 uVar10;
  undefined8 *puVar11;
  int *piVar12;
  uint uVar13;
  undefined1 uVar14;
  ulonglong uVar15;
  longlong *plVar16;
  ulonglong uVar17;
  longlong *plVar18;
  longlong *plVar19;
  undefined1 auStack_108 [32];
  undefined4 uStack_e8;
  undefined8 uStack_e0;
  ulonglong uStack_d8;
  undefined1 uStack_d0;
  byte bStack_c8;
  int iStack_c4;
  longlong *plStack_c0;
  undefined4 uStack_b8;
  longlong *plStack_b0;
  longlong lStack_a8;
  longlong lStack_a0;
  longlong lStack_98;
  longlong lStack_90;
  longlong lStack_88;
  longlong lStack_80;
  longlong lStack_78;
  longlong lStack_70;
  longlong lStack_68;
  ulonglong uStack_60;
  
  uStack_60 = _DAT_146061e68 ^ (ulonglong)auStack_108;
  uVar15 = (ulonglong)param_2;
  *(byte *)(param_1 + 0xa7) = param_2;
  uVar17 = 0;
  bStack_c8 = param_2;
  if ((param_1[0x9d] != 0) && ((0x2d < param_2 || ((0x200802008000U >> (uVar15 & 0x3f) & 1) == 0))))
  {
    uStack_d0 = 1;
    uStack_d8 = 0;
    uStack_e0 = 0;
    uStack_e8 = 0;
    FUN_14362ab80(param_1,param_1[0x9d],0x3f800000,0x3f800000);
  }
  FUN_141afe7e0(param_1,param_2);
  cVar2 = FUN_141a66420(param_1);
  if (cVar2 != '\0') {
    FUN_141afe820(param_1,param_2);
  }
  FUN_1418a2020(param_1);
  lVar7 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = *(longlong *)(lVar7 + 0x120);
  if (lVar7 == 0) goto code_r0x000141890157;
  lVar8 = FUN_141ad0c00();
  if ((*(int *)(*(longlong *)(lVar7 + 0x10) + 0x38) < *(int *)(lVar8 + 0x38)) ||
     (*(longlong *)
       (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8) !=
      lVar8 + 0x30)) goto code_r0x000141890157;
  iVar6 = *(int *)(lVar7 + 0xc);
  if (iVar6 < iRam00000001461958d4) {
    uVar13 = iVar6 >> 0x1f & 0xffff;
    uVar4 = iVar6 + uVar13;
    lVar8 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
            (longlong)(int)((uVar4 & 0xffff) - uVar13) * 0x18;
  }
  else {
    lVar8 = 0;
  }
  if ((*(uint *)(lVar8 + 8) >> 0x1d & 1) != 0) goto code_r0x000141890157;
  *(float *)(param_1 + 199) = (float)*(int *)(*(longlong *)(lVar7 + 0x280) + 0x188);
  *(float *)((longlong)param_1 + 0x63c) = (float)*(int *)(*(longlong *)(lVar7 + 0x280) + 0x188);
  lVar8 = FUN_141a59240(param_1,0);
  if (lVar8 == 0) goto code_r0x000141890157;
  iVar6 = *(int *)(lVar8 + 0xc);
  if (iVar6 < iRam00000001461958d4) {
    uVar13 = iVar6 >> 0x1f & 0xffff;
    uVar4 = iVar6 + uVar13;
    lVar9 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
            (longlong)(int)((uVar4 & 0xffff) - uVar13) * 0x18;
  }
  else {
    lVar9 = 0;
  }
  if ((*(uint *)(lVar9 + 8) >> 0x1d & 1) != 0) goto code_r0x000141890157;
  FUN_1414e04a0(param_1);
  switch(param_2) {
  case 10:
    FUN_1418947b0(param_1);
    FUN_141afe920(param_1,1);
    lVar7 = param_1[0x71];
    plVar19 = *(longlong **)(lVar7 + 0x300);
    plVar18 = plVar19 + *(int *)(lVar7 + 0x308);
    if (plVar19 != plVar18) {
      do {
        lVar7 = *plVar19;
        FUN_1415b2b30(lVar7,0);
        *(undefined1 *)(lVar7 + 0x2c0) = 0;
        plVar19 = plVar19 + 1;
      } while (plVar19 != plVar18);
      lVar7 = param_1[0x71];
    }
    FUN_141899fa0(lVar7,*(undefined1 *)(lVar8 + 0x42a));
    lVar7 = FUN_14361e4a0(param_1,0);
    if (lVar7 != 0) {
      lVar8 = FUN_141adcbd0();
      if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8
           ) == lVar8 + 0x30)) {
        iVar6 = *(int *)(lVar7 + 0xc);
        if (iVar6 < iRam00000001461958d4) {
          uVar13 = iVar6 >> 0x1f & 0xffff;
          uVar4 = iVar6 + uVar13;
          uVar17 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                   (longlong)(int)((uVar4 & 0xffff) - uVar13) * 0x18;
        }
        if ((*(uint *)(uVar17 + 8) >> 0x1d & 1) == 0) {
          func_0x00014387fd90(lVar7,0);
        }
      }
    }
    goto code_r0x00014189012a;
  default:
    (**(code **)(*(longlong *)param_1[0x60] + 0x280))((longlong *)param_1[0x60],1);
    (**(code **)(*(longlong *)param_1[0x61] + 0x280))((longlong *)param_1[0x61],1);
    break;
  case 0xf:
  case 0x14:
  case 0x19:
  case 0x1e:
    break;
  case 0x28:
    cVar3 = FUN_141a566e0(param_1);
    plVar18 = param_1 + 0xa4;
    iVar6 = (int)param_1[0xa5];
    cVar2 = *(char *)(*(longlong *)(lVar7 + 0x280) + 0x268);
    iVar5 = iVar6 + 1;
    *(int *)(param_1 + 0xa5) = iVar5;
    if (cVar3 == cVar2) {
      if (*(int *)((longlong)param_1 + 0x52c) < iVar5) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x82];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x87];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x88];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x83];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x84];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x89];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x8a];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x85];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x86];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      lVar9 = param_1[0x8b];
    }
    else {
      if (*(int *)((longlong)param_1 + 0x52c) < iVar5) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x87];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x82];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x83];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x88];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x89];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x84];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x85];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x8a];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = param_1[0x8b];
      iVar6 = (int)param_1[0xa5];
      *(int *)(param_1 + 0xa5) = iVar6 + 1;
      if (*(int *)((longlong)param_1 + 0x52c) < iVar6 + 1) {
        FUN_1408133f0(plVar18,iVar6);
      }
      lVar9 = param_1[0x86];
    }
    *(longlong *)(*plVar18 + (longlong)iVar6 * 8) = lVar9;
    plStack_b0 = (longlong *)param_1[0x82];
    lStack_a8 = param_1[0x83];
    lStack_a0 = param_1[0x84];
    lStack_98 = param_1[0x85];
    lStack_90 = param_1[0x86];
    plStack_c0 = (longlong *)0x0;
    uStack_b8 = 5;
    FUN_140863300(&plStack_c0,5);
    plVar18 = plStack_c0;
    *plStack_c0 = (longlong)plStack_b0;
    plStack_c0[1] = lStack_a8;
    plStack_c0[2] = lStack_a0;
    plStack_c0[3] = lStack_98;
    plStack_c0[4] = lStack_90;
    lStack_88 = param_1[0x87];
    lStack_80 = param_1[0x88];
    lStack_78 = param_1[0x89];
    lStack_70 = param_1[0x8a];
    lStack_68 = param_1[0x8b];
    plStack_b0 = (longlong *)0x0;
    lStack_a8 = CONCAT44(lStack_a8._4_4_,5);
    FUN_140863300(&plStack_b0,5);
    plVar19 = plStack_b0;
    *plStack_b0 = lStack_88;
    plStack_b0[1] = lStack_80;
    plStack_b0[2] = lStack_78;
    plStack_b0[3] = lStack_70;
    plStack_b0[4] = lStack_68;
    iVar6 = func_0x0001416725b0(*(undefined8 *)(lVar7 + 0x280));
    if (0 < iVar6) {
      plVar16 = plVar19;
      do {
        plVar1 = *(longlong **)(((longlong)plVar18 - (longlong)plVar19) + (longlong)plVar16);
        (**(code **)(*plVar1 + 0x280))(plVar1,4);
        (**(code **)(*(longlong *)*plVar16 + 0x280))((longlong *)*plVar16,4);
        uVar4 = (int)uVar17 + 1;
        uVar17 = (ulonglong)uVar4;
        plVar16 = plVar16 + 1;
        iVar6 = func_0x0001416725b0(*(undefined8 *)(lVar7 + 0x280));
      } while ((int)uVar4 < iVar6);
      plVar18 = plStack_c0;
    }
    FUN_141879ca0(param_1,1);
    lVar9 = *(longlong *)param_1[0x60];
    if (*(char *)(lVar8 + 0x459) == '\0') {
      (**(code **)(lVar9 + 0x280))((longlong *)param_1[0x60],1);
      uVar10 = 4;
    }
    else {
      (**(code **)(lVar9 + 0x280))();
      uVar10 = 1;
    }
    (**(code **)(*(longlong *)param_1[0x61] + 0x280))((longlong *)param_1[0x61],uVar10);
    cVar2 = FUN_141a566e0(param_1);
    FUN_141afe440(param_1,cVar2 == *(char *)(*(longlong *)(lVar7 + 0x280) + 0x268));
    if (plVar19 != (longlong *)0x0) {
      FUN_141ca4720(plVar19);
    }
    if (plVar18 != (longlong *)0x0) {
      FUN_141ca4720(plVar18);
    }
    goto code_r0x00014189012a;
  case 0x32:
    FUN_141879ca0(param_1,0x140000001);
    lVar7 = *(longlong *)param_1[0x60];
    if (*(char *)(lVar8 + 0x459) == '\0') {
      (**(code **)(lVar7 + 0x280))((longlong *)param_1[0x60],1);
      uVar10 = 4;
    }
    else {
      (**(code **)(lVar7 + 0x280))();
      uVar10 = 1;
    }
    (**(code **)(*(longlong *)param_1[0x61] + 0x280))((longlong *)param_1[0x61],uVar10);
    goto code_r0x0001418906cc;
  case 0x3c:
    FUN_141879ca0(param_1,0x140000001);
    lVar9 = *(longlong *)param_1[0x60];
    if (*(char *)(lVar8 + 0x459) == '\0') {
      (**(code **)(lVar9 + 0x280))((longlong *)param_1[0x60],1);
      uVar10 = 4;
    }
    else {
      (**(code **)(lVar9 + 0x280))();
      uVar10 = 1;
    }
    (**(code **)(*(longlong *)param_1[0x61] + 0x280))((longlong *)param_1[0x61],uVar10);
    plVar19 = *(longlong **)(*(longlong *)(lVar7 + 0x280) + 0x2a8);
    plVar18 = plVar19 + *(int *)(*(longlong *)(lVar7 + 0x280) + 0x2b0);
    for (; plVar19 != plVar18; plVar19 = plVar19 + 1) {
      if (*plVar19 == lVar8) {
        uVar14 = 1;
        goto code_r0x0001418907c0;
      }
    }
    uVar14 = 0;
code_r0x0001418907c0:
    cVar2 = FUN_141a566e0(param_1);
    FUN_141afe750(param_1,cVar2 == *(char *)(*(longlong *)(lVar7 + 0x280) + 0x2ca),uVar14);
code_r0x0001418906cc:
    param_1[0x5c] = 0;
    uVar10 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar7 = func_0x000143a637b0(uVar10,0);
    if (lVar7 != 0) {
      lVar8 = FUN_141b6f910();
      if (((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
          (*(longlong *)
            (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) +
            (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) &&
         (cVar2 = func_0x0001415c8f40(lVar7), cVar2 == '\0')) goto code_r0x00014189012a;
    }
    cVar2 = FUN_141a66420(param_1);
    if (cVar2 == '\0') {
      FUN_141877a80(param_1[0x92]);
      FUN_141afea20(param_1);
    }
    goto code_r0x00014189012a;
  case 0x46:
    lVar7 = FUN_14361e4a0(param_1,0);
    if (lVar7 != 0) {
      lVar9 = FUN_141adcbd0();
      if ((*(int *)(lVar9 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8
           ) == lVar9 + 0x30)) {
        iVar6 = *(int *)(lVar7 + 0xc);
        if (iVar6 < iRam00000001461958d4) {
          uVar13 = iVar6 >> 0x1f & 0xffff;
          uVar4 = iVar6 + uVar13;
          lVar9 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                  (longlong)(int)((uVar4 & 0xffff) - uVar13) * 0x18;
        }
        else {
          lVar9 = 0;
        }
        if ((*(uint *)(lVar9 + 8) >> 0x1d & 1) == 0) {
          FUN_141773db0(lVar7);
          lVar9 = func_0x0001414ddc50(param_1);
          lVar7 = FUN_1417631f0(lVar7);
          if ((lVar9 != 0) && (lVar7 != 0)) {
            plStack_b0 = (longlong *)0x0;
            lStack_a8 = 1;
            lStack_a0 = 0;
            lStack_98 = 0;
            puVar11 = (undefined8 *)func_0x00014178f2a0(lVar7,&plStack_c0);
            piVar12 = (int *)FUN_140e64850(lVar9 + 0x90,&iStack_c4,*puVar11);
            if (*piVar12 != -1) {
              puVar11 = (undefined8 *)func_0x00014178f2a0(lVar7,&plStack_c0);
              FUN_140e64850(lVar9 + 0x90,&iStack_c4,*puVar11);
              if (iStack_c4 != -1) {
                uVar17 = (longlong)iStack_c4 * 0x30 + *(longlong *)(lVar9 + 0x90);
              }
              plStack_b0 = *(longlong **)(uVar17 + 8);
              lStack_a8 = *(undefined8 *)(uVar17 + 0x10);
              lStack_a0 = *(longlong *)(uVar17 + 0x18);
              lStack_98 = *(longlong *)(uVar17 + 0x20);
            }
            FUN_141af1990(lVar7,&plStack_b0);
          }
        }
      }
    }
    FUN_141afe920(param_1,1);
    if (*(char *)(lVar8 + 0x459) != '\0') goto code_r0x000141890157;
code_r0x00014189012a:
    uVar15 = (ulonglong)bStack_c8;
    break;
  case 0x50:
    plVar18 = (longlong *)param_1[0xcb];
    if (plVar18 != (longlong *)0x0) {
      iVar6 = *(int *)((longlong)plVar18 + 0xc);
      if (iVar6 < iRam00000001461958d4) {
        uVar13 = iVar6 >> 0x1f & 0xffff;
        uVar4 = iVar6 + uVar13;
        lVar7 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                (longlong)(int)((uVar4 & 0xffff) - uVar13) * 0x18;
      }
      else {
        lVar7 = 0;
      }
      if ((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) {
        (**(code **)(*plVar18 + 0x290))(plVar18);
      }
    }
    if (param_1[0x8f] != 0) {
      uStack_d8 = uStack_d8 & 0xffffffffffffff00;
      uStack_e0 = CONCAT44(uStack_e0._4_4_,0x3f800000);
      uStack_e8 = 0;
      FUN_143173e50(param_1,param_1[0x8f],0,1);
    }
    if (*(char *)(lVar8 + 0x459) != '\0') goto code_r0x000141890157;
    FUN_141afe370(param_1);
    (**(code **)(*(longlong *)param_1[0x92] + 0x280))((longlong *)param_1[0x92],1);
    *(undefined1 *)(param_1 + 0xcc) = 0;
    break;
  case 0x55:
    if ((lVar8 != 0) && ((*(char *)(lVar8 + 0x5dc) != '\0' || (*(char *)(lVar8 + 0x459) != '\0'))))
    {
      FUN_141afe9a0(param_1,0x140000001);
    }
    break;
  case 0x5a:
    if ((lVar8 != 0) && ((*(char *)(lVar8 + 0x5dc) != '\0' || (*(char *)(lVar8 + 0x459) != '\0'))))
    {
      FUN_141afe9a0(param_1,0);
    }
  }
  cVar2 = FUN_141a66ad0(param_1);
  if (((cVar2 != '\0') && ((byte)uVar15 < 0x33)) && ((0x4210000000000U >> (uVar15 & 0x3f) & 1) != 0)
     ) {
    FUN_141878be0(param_1);
  }
code_r0x000141890157:
  FUN_1443f1b00(uStack_60 ^ (ulonglong)auStack_108);
  return;
}



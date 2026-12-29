// Requested: 14145da20
// Entry: 14145da20
// End: 14145edb8
// Status: ok

void FUN_14145da20(longlong *param_1,char param_2)

{
  int *piVar1;
  undefined1 *puVar2;
  undefined1 *puVar3;
  undefined1 uVar4;
  int iVar5;
  undefined1 uVar6;
  char cVar7;
  longlong lVar8;
  longlong lVar9;
  undefined8 uVar10;
  ulonglong uVar11;
  longlong *plVar12;
  undefined8 *puVar13;
  undefined1 *puVar14;
  undefined1 *puVar15;
  int iVar16;
  int iVar17;
  int *piVar18;
  int iVar19;
  ulonglong uVar20;
  longlong *plVar21;
  longlong *plVar22;
  longlong *plVar23;
  int *piVar24;
  longlong lVar25;
  longlong *plStack_368;
  int iStack_360;
  undefined4 uStack_35c;
  longlong *plStack_358;
  int iStack_350;
  undefined4 uStack_34c;
  longlong lStack_348;
  longlong *plStack_340;
  int iStack_338;
  undefined4 uStack_334;
  undefined1 uStack_330;
  int iStack_32c;
  undefined1 uStack_328;
  ulonglong uStack_320;
  undefined8 uStack_318;
  longlong lStack_310;
  ulonglong uStack_308;
  undefined1 uStack_300;
  int iStack_2fc;
  undefined1 uStack_2f8;
  longlong lStack_2f0;
  undefined8 uStack_2e8;
  longlong lStack_2e0;
  undefined8 uStack_2d8;
  undefined1 *puStack_2d0;
  undefined8 uStack_2c8;
  longlong lStack_2c0;
  int iStack_2b8;
  undefined4 uStack_2b4;
  undefined *puStack_2a8;
  undefined1 uStack_2a0;
  longlong lStack_298;
  int iStack_290;
  undefined4 uStack_28c;
  longlong lStack_288;
  int iStack_280;
  undefined4 uStack_27c;
  longlong lStack_278;
  int iStack_270;
  undefined4 uStack_26c;
  undefined1 uStack_268;
  undefined1 uStack_267;
  undefined1 uStack_266;
  undefined1 uStack_265;
  undefined1 uStack_264;
  char cStack_263;
  int iStack_260;
  int iStack_25c;
  longlong lStack_258;
  int iStack_250;
  undefined4 uStack_24c;
  longlong lStack_248;
  int iStack_240;
  undefined4 uStack_23c;
  longlong lStack_238;
  int iStack_230;
  undefined4 uStack_22c;
  undefined *puStack_228;
  undefined1 uStack_220;
  longlong lStack_218;
  int iStack_210;
  undefined4 uStack_20c;
  longlong lStack_208;
  int iStack_200;
  undefined4 uStack_1fc;
  longlong lStack_1f8;
  int iStack_1f0;
  undefined4 uStack_1ec;
  undefined1 uStack_1e8;
  undefined1 uStack_1e7;
  undefined1 uStack_1e6;
  undefined1 uStack_1e5;
  undefined1 uStack_1e4;
  char cStack_1e3;
  int iStack_1e0;
  int iStack_1dc;
  longlong lStack_1d8;
  int iStack_1d0;
  undefined4 uStack_1cc;
  longlong lStack_1c8;
  int iStack_1c0;
  undefined4 uStack_1bc;
  longlong lStack_1b8;
  int iStack_1b0;
  undefined4 uStack_1ac;
  longlong *plStack_1a8;
  undefined8 uStack_1a0;
  longlong *plStack_198;
  longlong lStack_190;
  undefined8 uStack_188;
  longlong lStack_180;
  undefined8 uStack_178;
  int *piStack_170;
  undefined1 *puStack_168;
  undefined1 uStack_160;
  undefined4 uStack_15c;
  undefined1 uStack_158;
  longlong lStack_150;
  int iStack_148;
  longlong alStack_140 [2];
  undefined1 uStack_130;
  undefined4 uStack_12c;
  undefined1 uStack_128;
  longlong lStack_120;
  int iStack_118;
  longlong alStack_110 [2];
  undefined1 auStack_100 [8];
  undefined1 auStack_f8 [8];
  longlong *plStack_f0;
  undefined1 auStack_e0 [8];
  longlong *plStack_d8;
  undefined *apuStack_c8 [2];
  longlong lStack_b8;
  int iStack_b0;
  longlong lStack_a8;
  longlong lStack_98;
  longlong lStack_78;
  longlong lStack_68;
  longlong lStack_58;
  
  if (*(char *)((longlong)param_1 + 0x1f2) != '\0') {
    return;
  }
  lVar8 = FUN_14361d840();
  if (lVar8 == 0) {
LAB_14145da9d:
    lStack_348 = 0;
  }
  else {
    lStack_348 = lVar8;
    lVar9 = FUN_141ad0c00();
    if ((*(int *)(*(longlong *)(lVar8 + 0x10) + 0x38) < *(int *)(lVar9 + 0x38)) ||
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8)
        != lVar9 + 0x30)) goto LAB_14145da9d;
  }
  lVar8 = (**(code **)(*param_1 + 0x160))(param_1);
  if (lVar8 != 0) {
    lVar8 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar8 = *(longlong *)(lVar8 + 0x180);
    if (lVar8 == 0) {
LAB_14145daee:
      lVar8 = 0;
    }
    else {
      lVar9 = FUN_141b559b0();
      if ((*(int *)(*(longlong *)(lVar8 + 0x10) + 0x38) < *(int *)(lVar9 + 0x38)) ||
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar8 + 0x10) + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8
           ) != lVar9 + 0x30)) goto LAB_14145daee;
    }
    cVar7 = func_0x000141f72220(lVar8);
    if (cVar7 != '\0') {
      lVar8 = *(longlong *)(lVar8 + 600);
      goto LAB_14145db09;
    }
  }
  lVar8 = 0;
LAB_14145db09:
  puVar14 = *(undefined1 **)(lVar8 + 0x88);
  *puVar14 = 1;
  plVar22 = (longlong *)(puVar14 + 8);
  plVar21 = (longlong *)*plVar22;
  puStack_2d0 = puVar14;
  plStack_198 = plVar22;
  for (iVar17 = *(int *)(puVar14 + 0x10); iVar17 != 0; iVar17 = iVar17 + -1) {
    if (*plVar21 != 0) {
      FUN_141ca4720();
    }
    plVar21 = plVar21 + 2;
  }
  *(undefined4 *)(puVar14 + 0x10) = 0;
  if (*(int *)(puVar14 + 0x14) != 0) {
    FUN_140813b30(plVar22,0);
  }
  plVar21 = (longlong *)(puVar14 + 0x18);
  plVar12 = (longlong *)*plVar21;
  plStack_358 = plVar21;
  for (iVar17 = *(int *)(puVar14 + 0x20); iVar17 != 0; iVar17 = iVar17 + -1) {
    if (*plVar12 != 0) {
      FUN_141ca4720();
    }
    plVar12 = plVar12 + 2;
  }
  *(undefined4 *)(puVar14 + 0x20) = 0;
  if (*(int *)(puVar14 + 0x24) != 0) {
    FUN_140813b30(plVar21,0);
  }
  plVar23 = (longlong *)(puVar14 + 0x28);
  plVar12 = (longlong *)*plVar23;
  plStack_340 = plVar23;
  for (iVar17 = *(int *)(puVar14 + 0x30); iVar17 != 0; iVar17 = iVar17 + -1) {
    if (*plVar12 != 0) {
      FUN_141ca4720();
    }
    plVar12 = plVar12 + 2;
  }
  *(undefined4 *)(puVar14 + 0x30) = 0;
  if (*(int *)(puVar14 + 0x34) != 0) {
    FUN_140813b30(plVar23,0);
  }
  puVar14 = puStack_2d0;
  plStack_368 = (longlong *)(puStack_2d0 + 0x38);
  FUN_14143f390(plStack_368,0);
  plStack_1a8 = (longlong *)(puVar14 + 0x48);
  FUN_14143f390(plStack_1a8,0);
  piVar18 = (int *)param_1[0x2e];
  piVar24 = piVar18 + (longlong)(int)param_1[0x2f] * 0x20;
  piStack_170 = piVar24;
  if (piVar18 != piVar24) {
    piVar18 = piVar18 + 10;
    do {
      uVar20 = 0;
      puStack_2a8 = &UNK_144b77188;
      uStack_2a0 = (undefined1)piVar18[-8];
      lStack_298 = 0;
      iStack_290 = piVar18[-4];
      uVar10 = *(undefined8 *)(piVar18 + -6);
      if (iStack_290 == 0) {
        uStack_28c = 0;
      }
      else {
        FUN_1408132f0(&lStack_298,iStack_290,0);
        func_0x0001443f7454(lStack_298,uVar10);
      }
      lStack_288 = 0;
      iStack_280 = *piVar18;
      uVar10 = *(undefined8 *)(piVar18 + -2);
      if (iStack_280 == 0) {
        uStack_27c = 0;
      }
      else {
        FUN_1408132f0(&lStack_288,iStack_280,0);
        func_0x0001443f7454(lStack_288,uVar10);
      }
      lStack_278 = 0;
      iStack_270 = piVar18[4];
      uVar10 = *(undefined8 *)(piVar18 + 2);
      if (iStack_270 == 0) {
        uStack_26c = 0;
      }
      else {
        FUN_1408132f0(&lStack_278,iStack_270,0);
        func_0x0001443f7454(lStack_278,uVar10);
      }
      uStack_268 = (undefined1)piVar18[6];
      uStack_267 = *(undefined1 *)((longlong)piVar18 + 0x19);
      uStack_266 = *(undefined1 *)((longlong)piVar18 + 0x1a);
      uStack_265 = *(undefined1 *)((longlong)piVar18 + 0x1b);
      uStack_264 = (undefined1)piVar18[7];
      cStack_263 = *(char *)((longlong)piVar18 + 0x1d);
      iStack_260 = piVar18[8];
      iStack_25c = piVar18[9];
      lStack_258 = 0;
      iStack_250 = piVar18[0xc];
      uVar10 = *(undefined8 *)(piVar18 + 10);
      if (iStack_250 == 0) {
        uStack_24c = 0;
      }
      else {
        FUN_1408132f0(&lStack_258,iStack_250,0);
        func_0x0001443f7454(lStack_258,uVar10);
      }
      lStack_248 = 0;
      iStack_240 = piVar18[0x10];
      uVar10 = *(undefined8 *)(piVar18 + 0xe);
      if (iStack_240 == 0) {
        uStack_23c = 0;
      }
      else {
        FUN_1408132f0(&lStack_248,iStack_240,0);
        func_0x0001443f7454(lStack_248,uVar10);
      }
      lStack_238 = 0;
      iStack_230 = piVar18[0x14];
      uVar10 = *(undefined8 *)(piVar18 + 0x12);
      if (iStack_230 == 0) {
        uStack_22c = 0;
      }
      else {
        FUN_1408132f0(&lStack_238,iStack_230,0);
        func_0x0001443f7454(lStack_238,uVar10);
      }
      if (cStack_263 == '\0') {
        iVar17 = (int)plVar22[1];
        *(int *)(plVar22 + 1) = iVar17 + 1;
        if (*(int *)((longlong)plVar22 + 0xc) < iVar17 + 1) {
          FUN_140813630(plVar22,iVar17);
        }
        lVar8 = lStack_298;
        puVar13 = (undefined8 *)((longlong)iVar17 * 0x10 + *plVar22);
        *puVar13 = 0;
        *(int *)(puVar13 + 1) = iStack_290;
        if (iStack_290 == 0) {
          *(undefined4 *)((longlong)puVar13 + 0xc) = 0;
        }
        else {
          FUN_1408132f0(puVar13,iStack_290,0);
          func_0x0001443f7454(*puVar13,lVar8);
        }
      }
      else {
        uStack_320 = 0;
        uStack_318 = 0;
        lStack_310 = 0;
        uStack_308 = 0;
        lStack_190 = 0;
        uStack_188 = 0;
        FUN_141c42ea0(&lStack_190,iStack_260);
        uVar11 = (ulonglong)((int)uStack_188 - 1);
        if ((int)uStack_188 == 0) {
          uVar11 = uVar20;
        }
        FUN_141d7dee0(auStack_100,uVar11,lStack_190,1);
        uVar10 = FUN_141a581c0(auStack_f8,param_1);
        puVar13 = (undefined8 *)FUN_141cc0d30(uVar10);
        lStack_2c0 = 0;
        iStack_2b8 = *(int *)(puVar13 + 1);
        uVar10 = *puVar13;
        if (iStack_2b8 == 0) {
          uStack_2b4 = 0;
        }
        else {
          FUN_1408132f0(&lStack_2c0,iStack_2b8,0);
          func_0x0001443f7454(lStack_2c0,uVar10);
        }
        plVar22 = plStack_f0;
        uVar11 = uVar20;
        if (plStack_f0 != (longlong *)0x0) {
          LOCK();
          plVar21 = plStack_f0 + 1;
          lVar8 = *plVar21;
          *(int *)plVar21 = (int)*plVar21 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plStack_f0)(plStack_f0);
            LOCK();
            piVar24 = (int *)((longlong)plVar22 + 0xc);
            iVar17 = *piVar24;
            *piVar24 = *piVar24 + -1;
            UNLOCK();
            if (iVar17 == 1) {
              (**(code **)(*plVar22 + 8))(plVar22,1);
            }
          }
          uVar20 = uStack_308 & 0xffffffff;
          uVar11 = uStack_320;
        }
        iVar17 = (int)uVar20;
        if (lStack_190 != 0) {
          FUN_141ca4720();
        }
        iVar16 = iStack_2b8;
        lVar8 = lStack_2c0;
        if ((iStack_2b8 == 0) || (iVar19 = iStack_2b8 + -1, iVar19 == 0)) {
          iVar16 = 0;
          uStack_318 = (ulonglong)uStack_318._4_4_ << 0x20;
        }
        else if (iVar19 < 1) {
          func_0x0001443f745a(0,lStack_2c0,(undefined2 *)((longlong)iVar19 * 2));
          *(undefined2 *)((longlong)iVar19 * 2) = 0;
          if (iVar16 != iVar19) {
            func_0x0001443f745a((longlong)iVar16 * 2,(longlong)(iVar16 - iVar19) * 2);
          }
          uStack_318 = CONCAT44(uStack_318._4_4_,iVar19);
          FUN_1408137c0(&uStack_320);
          uVar11 = uStack_320;
          iVar16 = (int)uStack_318;
          iVar17 = (int)uStack_308;
        }
        else {
          uStack_318 = (ulonglong)uStack_318._4_4_ << 0x20;
          FUN_140813ba0(&uStack_320,iStack_2b8);
          iVar16 = (int)uStack_318 + 1 + iVar19;
          uStack_318 = CONCAT44(uStack_318._4_4_,iVar16);
          if ((int)uStack_318._4_4_ < iVar16) {
            FUN_1408136b0(&uStack_320);
            iVar16 = (int)uStack_318;
          }
          uVar11 = uStack_320;
          func_0x0001443f7454(uStack_320,lVar8);
          *(undefined2 *)(uVar11 + (longlong)iVar19 * 2) = 0;
          iVar17 = (int)uStack_308;
        }
        iVar5 = iStack_260;
        uVar4 = uStack_2a0;
        iStack_32c = iStack_260;
        uVar6 = (undefined1)iStack_25c;
        uStack_328 = (undefined1)iStack_25c;
        uStack_330 = uStack_2a0;
        iVar19 = (int)plStack_368[1];
        *(int *)(plStack_368 + 1) = iVar19 + 1;
        if (*(int *)((longlong)plStack_368 + 0xc) < iVar19 + 1) {
          FUN_1408a2f70(plStack_368,iVar19);
        }
        puVar14 = (undefined1 *)((longlong)iVar19 * 0x30 + *plStack_368);
        *puVar14 = uVar4;
        *(int *)(puVar14 + 4) = iVar5;
        puVar14[8] = uVar6;
        puVar13 = (undefined8 *)(puVar14 + 0x10);
        *puVar13 = 0;
        *(int *)(puVar14 + 0x18) = iVar16;
        puStack_168 = puVar14;
        if (iVar16 == 0) {
          *(undefined4 *)(puVar14 + 0x1c) = 0;
        }
        else {
          FUN_1408132f0(puVar13,iVar16,0);
          func_0x0001443f7454(*puVar13,uVar11);
        }
        puVar13 = (undefined8 *)(puVar14 + 0x20);
        *puVar13 = 0;
        *(int *)(puVar14 + 0x28) = iVar17;
        if (iVar17 == 0) {
          *(undefined4 *)(puVar14 + 0x2c) = 0;
        }
        else {
          FUN_1408132f0(puVar13,iVar17,0);
          func_0x0001443f7454(*puVar13,lStack_310);
        }
        if (lStack_2c0 != 0) {
          FUN_141ca4720();
        }
        if (lStack_310 != 0) {
          FUN_141ca4720();
        }
        if (uVar11 != 0) {
          FUN_141ca4720(uVar11);
        }
        piVar24 = piStack_170;
      }
      puStack_2a8 = &UNK_144b77188;
      if (lStack_238 != 0) {
        FUN_141ca4720();
      }
      if (lStack_248 != 0) {
        FUN_141ca4720();
      }
      if (lStack_258 != 0) {
        FUN_141ca4720();
      }
      if (lStack_278 != 0) {
        FUN_141ca4720();
      }
      if (lStack_288 != 0) {
        FUN_141ca4720();
      }
      if (lStack_298 != 0) {
        FUN_141ca4720();
      }
      piVar1 = piVar18 + 0x16;
      piVar18 = piVar18 + 0x20;
      plVar22 = plStack_198;
    } while (piVar1 != piVar24);
    plVar21 = plStack_358;
  }
  piVar18 = (int *)param_1[0x30];
  plVar22 = (longlong *)(piVar18 + (longlong)(int)param_1[0x31] * 0x20);
  plStack_198 = plVar22;
  if ((longlong *)piVar18 != plVar22) {
    piVar18 = piVar18 + 10;
    do {
      puStack_228 = &UNK_144b77188;
      uStack_220 = (undefined1)piVar18[-8];
      lStack_218 = 0;
      iStack_210 = piVar18[-4];
      uVar10 = *(undefined8 *)(piVar18 + -6);
      if (iStack_210 == 0) {
        uStack_20c = 0;
      }
      else {
        FUN_1408132f0(&lStack_218,iStack_210,0);
        func_0x0001443f7454(lStack_218,uVar10);
      }
      lStack_208 = 0;
      iStack_200 = *piVar18;
      uVar10 = *(undefined8 *)(piVar18 + -2);
      if (iStack_200 == 0) {
        uStack_1fc = 0;
      }
      else {
        FUN_1408132f0(&lStack_208,iStack_200,0);
        func_0x0001443f7454(lStack_208,uVar10);
      }
      lStack_1f8 = 0;
      iStack_1f0 = piVar18[4];
      uVar10 = *(undefined8 *)(piVar18 + 2);
      if (iStack_1f0 == 0) {
        uStack_1ec = 0;
      }
      else {
        FUN_1408132f0(&lStack_1f8,iStack_1f0,0);
        func_0x0001443f7454(lStack_1f8,uVar10);
      }
      uStack_1e8 = (undefined1)piVar18[6];
      uStack_1e7 = *(undefined1 *)((longlong)piVar18 + 0x19);
      uStack_1e6 = *(undefined1 *)((longlong)piVar18 + 0x1a);
      uStack_1e5 = *(undefined1 *)((longlong)piVar18 + 0x1b);
      uStack_1e4 = (undefined1)piVar18[7];
      cStack_1e3 = *(char *)((longlong)piVar18 + 0x1d);
      iStack_1e0 = piVar18[8];
      iStack_1dc = piVar18[9];
      lStack_1d8 = 0;
      iStack_1d0 = piVar18[0xc];
      uVar10 = *(undefined8 *)(piVar18 + 10);
      if (iStack_1d0 == 0) {
        uStack_1cc = 0;
      }
      else {
        FUN_1408132f0(&lStack_1d8,iStack_1d0,0);
        func_0x0001443f7454(lStack_1d8,uVar10);
      }
      lStack_1c8 = 0;
      iStack_1c0 = piVar18[0x10];
      uVar10 = *(undefined8 *)(piVar18 + 0xe);
      if (iStack_1c0 == 0) {
        uStack_1bc = 0;
      }
      else {
        FUN_1408132f0(&lStack_1c8,iStack_1c0,0);
        func_0x0001443f7454(lStack_1c8,uVar10);
      }
      lStack_1b8 = 0;
      iStack_1b0 = piVar18[0x14];
      uVar10 = *(undefined8 *)(piVar18 + 0x12);
      if (iStack_1b0 == 0) {
        uStack_1ac = 0;
      }
      else {
        FUN_1408132f0(&lStack_1b8,iStack_1b0,0);
        func_0x0001443f7454(lStack_1b8,uVar10);
      }
      if (cStack_1e3 == '\0') {
        iVar17 = (int)plVar21[1];
        *(int *)(plVar21 + 1) = iVar17 + 1;
        if (*(int *)((longlong)plVar21 + 0xc) < iVar17 + 1) {
          FUN_140813630(plVar21,iVar17);
        }
        lVar8 = lStack_218;
        puVar13 = (undefined8 *)((longlong)iVar17 * 0x10 + *plVar21);
        *puVar13 = 0;
        *(int *)(puVar13 + 1) = iStack_210;
        if (iStack_210 == 0) {
          *(undefined4 *)((longlong)puVar13 + 0xc) = 0;
        }
        else {
          FUN_1408132f0(puVar13,iStack_210,0);
          func_0x0001443f7454(*puVar13,lVar8);
        }
      }
      else {
        lStack_2f0 = 0;
        uStack_2e8 = 0;
        lStack_2e0 = 0;
        uStack_2d8 = 0;
        lStack_180 = 0;
        uStack_178 = 0;
        FUN_141c42ea0(&lStack_180,iStack_1e0);
        if ((int)uStack_178 == 0) {
          iVar17 = 0;
        }
        else {
          iVar17 = (int)uStack_178 + -1;
        }
        FUN_141d7dee0(&piStack_170,iVar17,lStack_180,1);
        uVar10 = FUN_141a581c0(auStack_e0,param_1);
        puVar13 = (undefined8 *)FUN_141cc0d30(uVar10);
        plStack_368 = (longlong *)0x0;
        iStack_360 = *(int *)(puVar13 + 1);
        uVar10 = *puVar13;
        if (iStack_360 == 0) {
          uStack_35c = 0;
        }
        else {
          FUN_1408132f0(&plStack_368,iStack_360,0);
          func_0x0001443f7454(plStack_368,uVar10);
        }
        plVar22 = plStack_d8;
        lVar8 = 0;
        iVar17 = 0;
        if (plStack_d8 != (longlong *)0x0) {
          LOCK();
          plVar21 = plStack_d8 + 1;
          lVar8 = *plVar21;
          *(int *)plVar21 = (int)*plVar21 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plStack_d8)(plStack_d8);
            LOCK();
            piVar24 = (int *)((longlong)plVar22 + 0xc);
            iVar17 = *piVar24;
            *piVar24 = *piVar24 + -1;
            UNLOCK();
            if (iVar17 == 1) {
              (**(code **)(*plVar22 + 8))(plVar22,1);
            }
          }
          lVar8 = lStack_2f0;
          iVar17 = (int)uStack_2d8;
        }
        if (lStack_180 != 0) {
          FUN_141ca4720();
        }
        iVar16 = iStack_360;
        plVar22 = plStack_368;
        if ((iStack_360 == 0) || (iVar19 = iStack_360 + -1, iVar19 == 0)) {
          iVar16 = 0;
          uStack_2e8 = (ulonglong)uStack_2e8._4_4_ << 0x20;
        }
        else if (iVar19 < 1) {
          func_0x0001443f745a(0,plStack_368,(undefined2 *)((longlong)iVar19 * 2));
          *(undefined2 *)((longlong)iVar19 * 2) = 0;
          if (iVar16 != iVar19) {
            func_0x0001443f745a((longlong)iVar16 * 2,(longlong)(iVar16 - iVar19) * 2);
          }
          uStack_2e8 = CONCAT44(uStack_2e8._4_4_,iVar19);
          FUN_1408137c0(&lStack_2f0);
          lVar8 = lStack_2f0;
          iVar17 = (int)uStack_2d8;
          iVar16 = (int)uStack_2e8;
        }
        else {
          uStack_2e8 = (ulonglong)uStack_2e8._4_4_ << 0x20;
          FUN_140813ba0(&lStack_2f0,iStack_360);
          iVar16 = (int)uStack_2e8 + 1 + iVar19;
          uStack_2e8 = CONCAT44(uStack_2e8._4_4_,iVar16);
          if ((int)uStack_2e8._4_4_ < iVar16) {
            FUN_1408136b0(&lStack_2f0);
            iVar16 = (int)uStack_2e8;
          }
          lVar8 = lStack_2f0;
          func_0x0001443f7454(lStack_2f0,plVar22);
          *(undefined2 *)(lVar8 + (longlong)iVar19 * 2) = 0;
          iVar17 = (int)uStack_2d8;
        }
        iVar5 = iStack_1e0;
        uVar4 = uStack_220;
        iStack_2fc = iStack_1e0;
        uVar6 = (undefined1)iStack_1dc;
        uStack_2f8 = (undefined1)iStack_1dc;
        uStack_300 = uStack_220;
        iVar19 = (int)plStack_1a8[1];
        *(int *)(plStack_1a8 + 1) = iVar19 + 1;
        if (*(int *)((longlong)plStack_1a8 + 0xc) < iVar19 + 1) {
          FUN_1408a2f70(plStack_1a8,iVar19);
        }
        puVar14 = (undefined1 *)((longlong)iVar19 * 0x30 + *plStack_1a8);
        *puVar14 = uVar4;
        *(int *)(puVar14 + 4) = iVar5;
        puVar14[8] = uVar6;
        puVar13 = (undefined8 *)(puVar14 + 0x10);
        *puVar13 = 0;
        *(int *)(puVar14 + 0x18) = iVar16;
        puStack_168 = puVar14;
        if (iVar16 == 0) {
          *(undefined4 *)(puVar14 + 0x1c) = 0;
        }
        else {
          FUN_1408132f0(puVar13,iVar16,0);
          func_0x0001443f7454(*puVar13,lVar8);
        }
        puVar13 = (undefined8 *)(puVar14 + 0x20);
        *puVar13 = 0;
        *(int *)(puVar14 + 0x28) = iVar17;
        if (iVar17 == 0) {
          *(undefined4 *)(puVar14 + 0x2c) = 0;
        }
        else {
          FUN_1408132f0(puVar13,iVar17,0);
          func_0x0001443f7454(*puVar13,lStack_2e0);
        }
        if (plStack_368 != (longlong *)0x0) {
          FUN_141ca4720();
        }
        if (lStack_2e0 != 0) {
          FUN_141ca4720();
        }
        if (lVar8 != 0) {
          FUN_141ca4720(lVar8);
        }
        plVar21 = plStack_358;
        plVar22 = plStack_198;
      }
      puStack_228 = &UNK_144b77188;
      if (lStack_1b8 != 0) {
        FUN_141ca4720();
      }
      if (lStack_1c8 != 0) {
        FUN_141ca4720();
      }
      if (lStack_1d8 != 0) {
        FUN_141ca4720();
      }
      if (lStack_1f8 != 0) {
        FUN_141ca4720();
      }
      if (lStack_208 != 0) {
        FUN_141ca4720();
      }
      if (lStack_218 != 0) {
        FUN_141ca4720();
      }
      piVar24 = piVar18 + 0x16;
      piVar18 = piVar18 + 0x20;
    } while ((longlong *)piVar24 != plVar22);
  }
  plVar22 = plStack_340;
  lVar8 = param_1[0x32];
  lVar25 = (longlong)(int)param_1[0x33] * 0x80 + lVar8;
  lVar9 = lStack_348;
  puVar14 = puStack_2d0;
  for (; lStack_348 = lVar9, puStack_2d0 = puVar14, lVar8 != lVar25; lVar8 = lVar8 + 0x80) {
    FUN_141432850(apuStack_c8,lVar8);
    iVar17 = (int)plVar22[1];
    *(int *)(plVar22 + 1) = iVar17 + 1;
    if (*(int *)((longlong)plVar22 + 0xc) < iVar17 + 1) {
      FUN_140813630(plVar22,iVar17);
    }
    lVar9 = lStack_b8;
    puVar13 = (undefined8 *)((longlong)iVar17 * 0x10 + *plVar22);
    *puVar13 = 0;
    *(int *)(puVar13 + 1) = iStack_b0;
    if (iStack_b0 == 0) {
      *(undefined4 *)((longlong)puVar13 + 0xc) = 0;
    }
    else {
      FUN_1408132f0(puVar13,iStack_b0,0);
      func_0x0001443f7454(*puVar13,lVar9);
    }
    apuStack_c8[0] = &UNK_144b77188;
    if (lStack_58 != 0) {
      FUN_141ca4720();
    }
    if (lStack_68 != 0) {
      FUN_141ca4720();
    }
    if (lStack_78 != 0) {
      FUN_141ca4720();
    }
    if (lStack_98 != 0) {
      FUN_141ca4720();
    }
    if (lStack_a8 != 0) {
      FUN_141ca4720();
    }
    if (lStack_b8 != 0) {
      FUN_141ca4720();
    }
    lVar9 = lStack_348;
    puVar14 = puStack_2d0;
  }
  if (lVar9 != 0) {
    FUN_141775810(lVar9,puVar14[0x50] + puVar14[0x40] + puVar14[0x20] + puVar14[0x10]);
  }
  if (param_2 == '\0') {
    puVar3 = *(undefined1 **)(puVar14 + 0x38);
    iVar17 = *(int *)(puVar14 + 0x40);
    if (puVar3 != puVar3 + (longlong)iVar17 * 0x30) {
      puVar15 = puVar3 + 8;
      do {
        uStack_160 = puVar15[-8];
        uStack_15c = *(undefined4 *)(puVar15 + -4);
        uStack_158 = *puVar15;
        FUN_140805450(&lStack_150,puVar15 + 8);
        FUN_140805450(alStack_140,puVar15 + 0x18);
        lVar8 = lStack_150;
        plStack_1a8 = (longlong *)0x0;
        uStack_1a0 = 0;
        plStack_340 = (longlong *)0x0;
        lVar9 = (longlong)iStack_148;
        iStack_338 = iStack_148;
        if (iStack_148 == 0) {
          uStack_334 = 0;
        }
        else {
          FUN_1408132f0(&plStack_340,iStack_148,0);
          func_0x0001443f7454(plStack_340,lVar8,lVar9 * 2);
        }
        uVar10 = (**(code **)(*param_1 + 0x160))(param_1);
        FUN_141616870(uVar10,1,uStack_15c,uStack_158,&plStack_340,&plStack_1a8);
        if (alStack_140[0] != 0) {
          FUN_141ca4720();
        }
        if (lStack_150 != 0) {
          FUN_141ca4720();
        }
        puVar2 = puVar15 + 0x28;
        puVar15 = puVar15 + 0x30;
      } while (puVar2 != puVar3 + (longlong)iVar17 * 0x30);
      lVar9 = lStack_348;
    }
    puVar3 = *(undefined1 **)(puVar14 + 0x48);
    iVar17 = *(int *)(puVar14 + 0x50);
    if (puVar3 != puVar3 + (longlong)iVar17 * 0x30) {
      puVar15 = puVar3 + 8;
      do {
        uStack_130 = puVar15[-8];
        uStack_12c = *(undefined4 *)(puVar15 + -4);
        uStack_128 = *puVar15;
        FUN_140805450(&lStack_120,puVar15 + 8);
        FUN_140805450(alStack_110,puVar15 + 0x18);
        lVar8 = lStack_120;
        puStack_2d0 = (undefined1 *)0x0;
        uStack_2c8 = 0;
        plStack_358 = (longlong *)0x0;
        lVar9 = (longlong)iStack_118;
        iStack_350 = iStack_118;
        if (iStack_118 == 0) {
          uStack_34c = 0;
        }
        else {
          FUN_1408132f0(&plStack_358,iStack_118,0);
          func_0x0001443f7454(plStack_358,lVar8,lVar9 * 2);
        }
        uVar10 = (**(code **)(*param_1 + 0x160))(param_1);
        FUN_141616870(uVar10,2,uStack_12c,uStack_128,&plStack_358,&puStack_2d0);
        if (alStack_110[0] != 0) {
          FUN_141ca4720();
        }
        if (lStack_120 != 0) {
          FUN_141ca4720();
        }
        puVar2 = puVar15 + 0x28;
        puVar15 = puVar15 + 0x30;
      } while (puVar2 != puVar3 + (longlong)iVar17 * 0x30);
      lVar9 = lStack_348;
    }
    if (lVar9 != 0) {
      *(undefined4 *)(lVar9 + 0x4b4) = *(undefined4 *)(puVar14 + 0x30);
    }
  }
  return;
}


// Function: FUN_14168afc0
// Entry: 14168afc0
// Status: ok

undefined8 FUN_14168afc0(longlong param_1)

{
  longlong lVar1;
  bool bVar2;
  
  switch(*(undefined1 *)(*(longlong *)(param_1 + 0x118) + 0x368)) {
  case 1:
  case 3:
  case 4:
  case 5:
  case 6:
  case 7:
  case 8:
    goto code_r0x00014168aff4;
  case 2:
    return 1;
  default:
    lVar1 = FUN_1414e04a0(param_1);
    if (*(char *)(lVar1 + 0x178) == '\x05') {
      lVar1 = func_0x000141445db0(param_1);
      if (*(char *)(lVar1 + 0xc1) == '\x01') {
        return 1;
      }
      lVar1 = func_0x000141445db0(param_1);
      if (*(char *)(lVar1 + 0xc1) == '\x02') {
        return 1;
      }
      lVar1 = func_0x000141445db0(param_1);
      if (*(char *)(lVar1 + 0xc1) == '\x03') {
        return 1;
      }
      lVar1 = FUN_1414e04a0(param_1);
      if (*(char *)(lVar1 + 0x1d4) == '\x01') {
        return 1;
      }
      lVar1 = FUN_1414e04a0(param_1);
      if (*(char *)(lVar1 + 0x1d4) == '\x02') {
        return 1;
      }
      lVar1 = FUN_1414e04a0(param_1);
      bVar2 = *(char *)(lVar1 + 0x1d4) == '\x03';
    }
    else {
      bVar2 = *(char *)(lVar1 + 0x178) == '\a';
    }
    if (bVar2) {
      return 1;
    }
code_r0x00014168aff4:
    return 0;
  }
}



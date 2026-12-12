export function download(csv) {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }));
  link.download = 'calculator.csv';
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 30000);
}

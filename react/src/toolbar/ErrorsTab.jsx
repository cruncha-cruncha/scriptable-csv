export const ErrorsTab = () => {
  const handleTest = () => {
    console.log('Test button clicked');
  }
  
  return (
    <div className="m-2 mt-0">
      <p>Errors</p>
      <button onClick={handleTest} className="cursor-pointer">test</button>
    </div>
  );
};
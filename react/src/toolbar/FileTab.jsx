export const FileTab = () => {
  const StyledButton = ({ children, className, ...props }) => (
    <button
      className={`mx-2 cursor-pointer rounded-md bg-sky-950 p-2 text-right text-stone-50 hover:bg-sky-700 dark:bg-blue-50 dark:text-stone-950 dark:hover:bg-blue-300 ${className}`}
      {...props}>
      {children}
    </button>
  );

  const handleOpen = () => {
    console.log("Open file dialog");
  };

  const handleNew = () => {
    console.log("New file dialog");
  };

  const handleSave = () => {
    console.log("Save file dialog");
  };

  const handleSaveAs = () => {
    console.log("Save As file dialog");
  };

  return (
    <div className="flex flex-col gap-2">
      <StyledButton onClick={handleOpen}>Open</StyledButton>
      <StyledButton onClick={handleNew}>New</StyledButton>
      <StyledButton onClick={handleSave}>Save</StyledButton>
      <StyledButton onClick={handleSaveAs}>Save As</StyledButton>
    </div>
  );
};
